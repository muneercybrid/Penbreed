use axum::{extract::State, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::process::Command;
use uuid::Uuid;

use crate::AppState;

#[derive(Deserialize)]
pub struct WebScanReq {
    pub target: String,
    pub scan_type: String,  // "nuclei" or "ffuf"
}

/// Run Nuclei against a target. Parses JSON output into findings.
pub async fn run_nuclei_scan(
    State(state): State<AppState>,
    Json(payload): Json<WebScanReq>,
) -> Json<Value> {
    if let Err(e) = penbreed_scope::validate_target(&payload.target) {
        return Json(json!({"error": e}));
    }

    // Normalize target to full URL
    let target_url = if payload.target.starts_with("http") {
        payload.target.clone()
    } else {
        format!("http://{}", payload.target)
    };

    let guard = state.pool.read().await;
    let pool = match guard.as_ref() {
        Some(p) => p.clone(),
        None => return Json(json!({"error": "DB not connected"})),
    };
    drop(guard);

    // Create task record
    let task_id = match penbreed_db::tasks::create(
        &pool, "Nuclei Vulnerability Scan", "nuclei", &payload.target
    ).await {
        Ok(id) => id,
        Err(e) => return Json(json!({"error": format!("Failed to create task: {}", e)})),
    };

    let _ = penbreed_db::audit::log(&pool, Some(task_id), "TASK_CREATED",
        &format!("Nuclei scan on {}", target_url)).await;
    let _ = penbreed_db::tasks::mark_running(&pool, &task_id).await;

    // Run nuclei with JSON output. Timeout 300s.
    let result = Command::new("nuclei")
        .args([
            "-u", &target_url,
            "-jsonl",          // one JSON per line
            "-silent",
            "-nc",             // no color
            "-timeout", "10",
            "-retries", "1",
            "-severity", "info,low,medium,high,critical",
        ])
        .output()
        .await;

    match result {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).to_string();

            // Parse each line as JSON (nuclei JSONL format)
            let mut inserted = 0;
            let mut skipped = 0;

            for line in stdout.lines() {
                let line = line.trim();
                if line.is_empty() { continue; }

                let parsed: Value = match serde_json::from_str(line) {
                    Ok(v) => v,
                    Err(_) => { skipped += 1; continue; }
                };

                let template_id = parsed.get("template-id")
                    .and_then(|v| v.as_str()).unwrap_or("");
                let info = parsed.get("info").cloned().unwrap_or(json!({}));
                let title = info.get("name")
                    .and_then(|v| v.as_str()).unwrap_or(template_id);
                let severity = info.get("severity")
                    .and_then(|v| v.as_str()).unwrap_or("info");
                let description = info.get("description")
                    .and_then(|v| v.as_str());

                // CVSS: nuclei puts it in classification.cvss-score
                let cvss = info.get("classification")
                    .and_then(|c| c.get("cvss-score"))
                    .and_then(|v| v.as_f64());
                // CVE ID: classification.cve-id (may be a string or array)
                let cve_id = info.get("classification")
                    .and_then(|c| c.get("cve-id"))
                    .and_then(|v| v.as_str());

                let host = parsed.get("host")
                    .and_then(|v| v.as_str()).unwrap_or(&target_url);
                let matched_at = parsed.get("matched-at")
                    .and_then(|v| v.as_str());
                let evidence = parsed.get("matcher-name")
                    .and_then(|v| v.as_str());
                let remediation = info.get("remediation")
                    .and_then(|v| v.as_str());
                let references = info.get("reference");

                if template_id.is_empty() { skipped += 1; continue; }

                let new_finding = penbreed_db::findings::NewFinding {
                    asset_id: None,
                    task_id: Some(task_id),
                    tool_id: "nuclei",
                    template_id: Some(template_id),
                    title,
                    description,
                    severity,
                    cvss_score: cvss,
                    cve_id,
                    host,
                    matched_at,
                    evidence,
                    remediation,
                    references_json: references.cloned(),
                    raw_json: parsed.clone(),
                };

                if penbreed_db::findings::upsert(&pool, new_finding).await.is_ok() {
                    inserted += 1;
                } else {
                    skipped += 1;
                }
            }

            let _ = penbreed_db::audit::log(&pool, Some(task_id), "TASK_COMPLETED",
                &format!("Nuclei: {} findings, {} skipped", inserted, skipped)).await;
            let _ = penbreed_db::tasks::mark_completed(
                &pool, &task_id,
                out.status.code(),
                &format!("Parsed {} findings from {} output lines", inserted, stdout.lines().count()),
                &stderr
            ).await;

            Json(json!({
                "task_id": task_id,
                "status": "completed",
                "findings_inserted": inserted,
                "lines_skipped": skipped,
            }))
        }
        Err(e) => {
            let _ = penbreed_db::audit::log(&pool, Some(task_id), "TASK_FAILED",
                &format!("nuclei exec failed: {}", e)).await;
            let _ = penbreed_db::tasks::mark_failed(&pool, &task_id, &e.to_string()).await;
            Json(json!({"error": format!("Failed to spawn nuclei: {}", e)}))
        }
    }
}

pub async fn list_findings(State(state): State<AppState>) -> Json<Value> {
    let guard = state.pool.read().await;
    let pool = match guard.as_ref() {
        Some(p) => p,
        None => return Json(json!({"error": "DB not connected"})),
    };

    let findings = penbreed_db::findings::list_recent(pool, 200).await.unwrap_or_default();
    let counts = penbreed_db::findings::counts_by_severity(pool).await.unwrap_or_default();

    Json(json!({
        "findings": findings,
        "counts": counts,
    }))
}
