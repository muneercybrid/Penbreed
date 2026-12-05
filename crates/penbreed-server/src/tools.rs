use axum::{extract::State, Json};
use serde::Serialize;
use serde_json::{json, Value};
use tokio::process::Command;

use crate::AppState;

#[derive(Serialize, sqlx::FromRow)]
pub struct ToolCatalogueEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub license: String,
    pub apt_package: Option<String>,
    pub binary_name: String,
}

#[derive(Serialize)]
pub struct ToolWithStatus {
    #[serde(flatten)]
    pub tool: ToolCatalogueEntry,
    pub installed: bool,
    pub version: Option<String>,
}

pub async fn list_tools(State(state): State<AppState>) -> Json<Value> {
    let guard = state.pool.read().await;
    let pool = match guard.as_ref() {
        Some(p) => p,
        None => return Json(json!({"error": "DB not connected"})),
    };

    let tools: Vec<ToolCatalogueEntry> = match sqlx::query_as(
        "SELECT id, name, description, category, license, apt_package, binary_name FROM tool_catalogue ORDER BY category, name"
    ).fetch_all(pool).await {
        Ok(t) => t,
        Err(e) => return Json(json!({"error": e.to_string()})),
    };

    let mut results = Vec::new();
    for tool in tools {
        let which_out = Command::new("which").arg(&tool.binary_name).output().await;
        let installed = which_out.as_ref().map(|o| o.status.success()).unwrap_or(false);

        let mut version = None;
        if installed {
            let version_fut = Command::new(&tool.binary_name).arg("--version").output();
            if let Ok(Ok(out)) = tokio::time::timeout(std::time::Duration::from_millis(500), version_fut).await {
                let mut text = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if text.is_empty() {
                    text = String::from_utf8_lossy(&out.stderr).trim().to_string();
                }
                if let Some(line) = text.lines().next() {
                    version = Some(line.chars().take(60).collect());
                }
            }
        }

        results.push(ToolWithStatus { tool, installed, version });
    }

    Json(json!(results))
}

pub async fn install_tool(
    State(state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Json<Value> {
    let guard = state.pool.read().await;
    let pool = match guard.as_ref() {
        Some(p) => p,
        None => return Json(json!({"error": "DB not connected"})),
    };

    let tool: Option<(Option<String>, String)> = sqlx::query_as(
        "SELECT apt_package, name FROM tool_catalogue WHERE id = $1"
    ).bind(&id).fetch_optional(pool).await.ok().flatten();

    let (apt_pkg, tool_name) = match tool {
        Some((Some(pkg), name)) => (pkg, name),
        Some((None, _)) => return Json(json!({"error": "No apt package defined for this tool"})),
        None => return Json(json!({"error": "Tool not found in catalogue"})),
    };

    drop(guard);

    tracing::info!("Installing tool: {} via apt-get install {}", tool_name, apt_pkg);

    let output = Command::new("sudo")
        .args(["apt-get", "install", "-y", &apt_pkg])
        .output()
        .await;

    match output {
        Ok(out) if out.status.success() => {
            Json(json!({"status": "success", "message": format!("{} installed successfully", tool_name)}))
        }
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).to_string();
            Json(json!({"error": format!("Installation failed: {}", err)}))
        }
        Err(e) => Json(json!({"error": format!("Failed to run apt: {}", e)})),
    }
}
