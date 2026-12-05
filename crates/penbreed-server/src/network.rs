use axum::{extract::State, Json};
use serde_json::{json, Value};
use tokio::process::Command;
use crate::AppState;

pub async fn run_network_scan(
    State(state): State<AppState>,
    Json(payload): Json<Value>,
) -> Json<Value> {
    let target = match payload.get("target").and_then(|t| t.as_str()) {
        Some(t) => t.to_string(),
        None => return Json(json!({"error": "No target provided"})),
    };

    if let Err(e) = penbreed_scope::validate_target(&target) {
        return Json(json!({"error": e}));
    }

    let guard = state.pool.read().await;
    let pool = match guard.as_ref() {
        Some(p) => p.clone(),
        None => return Json(json!({"error": "DB not connected"})),
    };
    drop(guard);

    let output = Command::new("nmap")
        .args(["-sV", "-T4", "-oG", "-", &target])
        .output()
        .await;

    let output = match output {
        Ok(o) => o,
        Err(e) => return Json(json!({"error": format!("Failed to run nmap: {}", e)})),
    };

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut assets_found = 0;
    let mut services_found = 0;

    for line in stdout.lines() {
        if !line.starts_with("Host:") || !line.contains("Ports:") { continue; }

        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 2 { continue; }

        let host_part = parts[0].trim_start_matches("Host: ").trim();
        let (ip, hostname) = if host_part.contains('(') {
            let idx = host_part.find('(').unwrap();
            let ip = host_part[..idx].trim();
            let host = host_part[idx+1..].trim_end_matches(')').trim();
            (ip.to_string(), if host.is_empty() { None } else { Some(host.to_string()) })
        } else {
            (host_part.to_string(), None)
        };

        let asset_id = match penbreed_db::assets::upsert_asset(&pool, &ip, hostname.as_deref()).await {
            Ok(id) => { assets_found += 1; id }
            Err(e) => return Json(json!({"error": format!("DB Error: {}", e)})),
        };

        let ports_part = parts[1].trim_start_matches("Ports: ").trim();
        for svc in ports_part.split(", ") {
            let fields: Vec<&str> = svc.split('/').collect();
            if fields.len() >= 7 && fields[1] == "open" {
                let port: i32 = fields[0].parse().unwrap_or(0);
                let proto = fields[2];
                let service = fields[4];
                let version = fields[6];
                let _ = penbreed_db::assets::add_service(&pool, &asset_id, port, proto, service, version).await;
                services_found += 1;
            }
        }
    }

    Json(json!({
        "status": "completed",
        "target": target,
        "assets_found": assets_found,
        "services_found": services_found
    }))
}

pub async fn list_assets(State(state): State<AppState>) -> Json<Value> {
    let guard = state.pool.read().await;
    let pool = match guard.as_ref() {
        Some(p) => p,
        None => return Json(json!({"error": "DB not connected"})),
    };

    let assets = sqlx::query_as::<_, (String, Option<String>, String)>(
        "SELECT a.ip_address, a.hostname,
                COALESCE(string_agg(s.port || '/' || s.protocol || ' (' || s.service || ')', ', '), 'None')
         FROM assets a
         LEFT JOIN asset_services s ON s.asset_id = a.id
         GROUP BY a.ip_address, a.hostname
         ORDER BY a.ip_address"
    ).fetch_all(pool).await.unwrap_or_default();

    Json(json!(assets))
}
