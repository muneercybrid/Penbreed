use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Task {
    pub id: Uuid,
    pub name: String,
    pub tool_id: String,
    pub target: String,
    pub status: String,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

pub async fn create(pool: &PgPool, name: &str, tool_id: &str, target: &str) -> sqlx::Result<Uuid> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO security_tasks (id, name, tool_id, target, status)
         VALUES ($1, $2, $3, $4, 'pending')",
    )
    .bind(id).bind(name).bind(tool_id).bind(target)
    .execute(pool).await?;
    Ok(id)
}

pub async fn mark_running(pool: &PgPool, id: &Uuid) -> sqlx::Result<()> {
    sqlx::query("UPDATE security_tasks SET status = 'running', started_at = now() WHERE id = $1")
        .bind(id).execute(pool).await?;
    Ok(())
}

pub async fn mark_completed(
    pool: &PgPool, id: &Uuid, exit_code: Option<i32>, stdout: &str, stderr: &str,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE security_tasks
         SET status = 'completed', exit_code = $2, stdout = $3, stderr = $4, completed_at = now()
         WHERE id = $1",
    )
    .bind(id).bind(exit_code).bind(stdout).bind(stderr)
    .execute(pool).await?;
    Ok(())
}

pub async fn mark_failed(pool: &PgPool, id: &Uuid, error: &str) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE security_tasks
         SET status = 'failed', stderr = $2, completed_at = now()
         WHERE id = $1",
    )
    .bind(id).bind(error).execute(pool).await?;
    Ok(())
}

pub async fn mark_cancelled(pool: &PgPool, id: &Uuid) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE security_tasks
         SET status = 'cancelled', completed_at = now()
         WHERE id = $1",
    )
    .bind(id).execute(pool).await?;
    Ok(())
}

pub async fn get(pool: &PgPool, id: &Uuid) -> sqlx::Result<Option<Task>> {
    sqlx::query_as::<_, Task>(
        "SELECT id, name, tool_id, target, status, exit_code, stdout, stderr,
                created_at, started_at, completed_at
         FROM security_tasks WHERE id = $1",
    )
    .bind(id).fetch_optional(pool).await
}

pub async fn list_recent(pool: &PgPool, limit: i64) -> sqlx::Result<Vec<Task>> {
    sqlx::query_as::<_, Task>(
        "SELECT id, name, tool_id, target, status, exit_code, stdout, stderr,
                created_at, started_at, completed_at
         FROM security_tasks ORDER BY created_at DESC LIMIT $1",
    )
    .bind(limit).fetch_all(pool).await
}
