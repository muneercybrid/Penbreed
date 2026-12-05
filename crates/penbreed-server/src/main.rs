use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use tokio_util::sync::CancellationToken;
use tower_http::services::{ServeDir, ServeFile};
use uuid::Uuid;

mod network;
mod websec;
mod tools;

#[derive(Clone)]
pub struct AppState {
    pub db_url: String,
    pub pool: Arc<RwLock<Option<sqlx::PgPool>>>,
    pub cancels: Arc<Mutex<HashMap<Uuid, CancellationToken>>>,
}

#[derive(Serialize)]
struct DbHealth { connected: bool, server_version: Option<String>, error: Option<String> }

#[derive(Serialize)]
struct SystemInfo { cpu_count: usize, total_mem_kb: u64, available_mem_kb: u64, process_rss_kb: u64 }

async fn db_health(axum::extract::State(state): axum::extract::State<AppState>) -> Json<DbHealth> {
    if state.db_url.is_empty() {
        return Json(DbHealth { connected: false, server_version: None, error: Some("PENBREED_DB_URL not set".into()) });
    }
    let guard = state.pool.read().await;
    if let Some(pool) = guard.as_ref() {
        if let Ok((v,)) = sqlx::query_as::<_, (String,)>("SELECT version()").fetch_one(pool).await {
            return Json(DbHealth { connected: true, server_version: Some(v), error: None });
        }
    }
    drop(guard);
    match penbreed_db::pool::connect(&state.db_url).await {
        Ok(pool) => {
            if let Ok((v,)) = sqlx::query_as::<_, (String,)>("SELECT version()").fetch_one(&pool).await {
                *state.pool.write().await = Some(pool);
                Json(DbHealth { connected: true, server_version: Some(v), error: None })
            } else {
                Json(DbHealth { connected: false, server_version: None, error: Some("Ping failed".into()) })
            }
        }
        Err(e) => Json(DbHealth { connected: false, server_version: None, error: Some(e.to_string()) }),
    }
}

async fn system_info() -> Json<SystemInfo> {
    let content = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mut total = 0; let mut avail = 0;
    for line in content.lines() {
        if let Some(r) = line.strip_prefix("MemTotal:") { total = r.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0); }
        if let Some(r) = line.strip_prefix("MemAvailable:") { avail = r.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0); }
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let mut rss = 0;
    for line in status.lines() {
        if let Some(r) = line.strip_prefix("VmRSS:") { rss = r.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(0); }
    }
    Json(SystemInfo {
        cpu_count: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1),
        total_mem_kb: total,
        available_mem_kb: avail,
        process_rss_kb: rss,
    })
}

async fn get_settings(axum::extract::State(state): axum::extract::State<AppState>) -> Json<Value> {
    let guard = state.pool.read().await;
    if let Some(pool) = guard.as_ref() {
        if let Ok(Some(val)) = penbreed_db::settings::get(pool, "app_config").await { return Json(val); }
    }
    Json(json!({ "operator_name": "", "default_timeout": 300 }))
}

async fn save_settings(
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(payload): Json<Value>,
) -> axum::http::StatusCode {
    let guard = state.pool.read().await;
    if let Some(pool) = guard.as_ref() {
        if penbreed_db::settings::set(pool, "app_config", &payload).await.is_ok() {
            return axum::http::StatusCode::OK;
        }
    }
    axum::http::StatusCode::INTERNAL_SERVER_ERROR
}

#[derive(serde::Deserialize)]
struct RunTaskReq { target: String }

async fn run_task(
    axum::extract::State(state): axum::extract::State<AppState>,
    Json(payload): Json<RunTaskReq>,
) -> Json<Value> {
    if let Err(e) = penbreed_scope::validate_target(&payload.target) {
        return Json(json!({"error": e}));
    }
    let guard = state.pool.read().await;
    let pool = match guard.as_ref() { Some(p) => p.clone(), None => return Json(json!({"error": "Database not connected"})) };
    drop(guard);

    let task_id = match penbreed_db::tasks::create(&pool, "Nmap Fast Scan", "nmap", &payload.target).await {
        Ok(id) => id,
        Err(e) => return Json(json!({"error": format!("Failed to create task: {}", e)})),
    };

    let _ = penbreed_db::audit::log(&pool, Some(task_id), "TASK_CREATED",
        &format!("Target: {}", payload.target)).await;

    let token = CancellationToken::new();
    state.cancels.lock().await.insert(task_id, token.clone());

    let target = payload.target.clone();
    let pool_bg = pool.clone();
    let cancels_bg = state.cancels.clone();

    tokio::spawn(async move {
        let _ = penbreed_db::tasks::mark_running(&pool_bg, &task_id).await;
        let result = penbreed_exec::run_command("nmap", &["-F", &target], 60, token).await;
        match result {
            Ok(out) => {
                let _ = penbreed_db::audit::log(&pool_bg, Some(task_id), "TASK_COMPLETED",
                    &format!("Exit: {:?}", out.exit_code)).await;
                let _ = penbreed_db::tasks::mark_completed(&pool_bg, &task_id, out.exit_code, &out.stdout, &out.stderr).await;
            }
            Err(e) => {
                if e == "Command cancelled by user" {
                    let _ = penbreed_db::audit::log(&pool_bg, Some(task_id), "TASK_CANCELLED", "Cancelled by user").await;
                    let _ = penbreed_db::tasks::mark_cancelled(&pool_bg, &task_id).await;
                } else {
                    let _ = penbreed_db::audit::log(&pool_bg, Some(task_id), "TASK_FAILED", &e).await;
                    let _ = penbreed_db::tasks::mark_failed(&pool_bg, &task_id, &e).await;
                }
            }
        }
        cancels_bg.lock().await.remove(&task_id);
    });

    Json(json!({ "task_id": task_id, "status": "pending" }))
}

async fn cancel_task(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
) -> Json<Value> {
    let cancels = state.cancels.lock().await;
    if let Some(token) = cancels.get(&id) {
        token.cancel();
        Json(json!({"status": "cancelled"}))
    } else {
        Json(json!({"error": "Task not found or already finished"}))
    }
}

async fn list_tasks(axum::extract::State(state): axum::extract::State<AppState>) -> Json<Value> {
    let guard = state.pool.read().await;
    let pool = match guard.as_ref() { Some(p) => p, None => return Json(json!([])) };
    match penbreed_db::tasks::list_recent(pool, 50).await {
        Ok(tasks) => Json(json!(tasks)),
        Err(_) => Json(json!([])),
    }
}

async fn get_task(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::extract::Path(id): axum::extract::Path<Uuid>,
) -> Json<Value> {
    let guard = state.pool.read().await;
    let pool = match guard.as_ref() { Some(p) => p, None => return Json(json!({"error": "DB not connected"})) };
    match penbreed_db::tasks::get(pool, &id).await {
        Ok(Some(task)) => Json(json!(task)),
        Ok(None) => Json(json!({"error": "Not found"})),
        Err(e) => Json(json!({"error": e.to_string()})),
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let db_url = std::env::var("PENBREED_DB_URL").unwrap_or_default();
    let state = AppState {
        db_url: db_url.clone(),
        pool: Arc::new(RwLock::new(None)),
        cancels: Arc::new(Mutex::new(HashMap::new())),
    };

    if !db_url.is_empty() {
        match penbreed_db::pool::connect(&db_url).await {
            Ok(pool) => {
                tracing::info!("Connected to database on startup.");
                *state.pool.write().await = Some(pool);
            }
            Err(e) => tracing::error!("Failed to connect to database on startup: {}", e),
        }
    }

    let dist_path = std::path::PathBuf::from("apps/desktop/dist");

    let app = Router::new()
        .route("/api/health", get(db_health))
        .route("/api/system", get(system_info))
        .route("/api/settings", get(get_settings).post(save_settings))
        .route("/api/tasks/run", post(run_task))
        .route("/api/tasks", get(list_tasks))
        .route("/api/tasks/{id}", get(get_task))
        .route("/api/tasks/{id}/cancel", post(cancel_task))
        .route("/api/tools", get(tools::list_tools))
        .route("/api/tools/{id}/install", post(tools::install_tool))
        .route("/api/network/scan", post(network::run_network_scan))
        .route("/api/assets", get(network::list_assets))
        .route("/api/web/scan", post(websec::run_nuclei_scan))
        .route("/api/findings", get(websec::list_findings))
        .fallback_service(ServeDir::new(&dist_path).fallback(ServeFile::new(dist_path.join("index.html"))))
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("Backend listening on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
