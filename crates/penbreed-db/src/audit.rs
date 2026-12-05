use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn log(
    pool: &PgPool,
    task_id: Option<Uuid>,
    action: &str,
    details: &str,
) -> sqlx::Result<()> {
    let prev: Option<(String,)> = sqlx::query_as(
        "SELECT hash FROM audit_logs ORDER BY created_at DESC LIMIT 1"
    ).fetch_optional(pool).await?;

    let prev_hash = prev.map(|r| r.0).unwrap_or_else(|| "GENESIS".to_string());

    let mut hasher = Sha256::new();
    hasher.update(prev_hash.as_bytes());
    hasher.update(action.as_bytes());
    hasher.update(details.as_bytes());
    let hash = format!("{:x}", hasher.finalize());

    sqlx::query(
        "INSERT INTO audit_logs (id, task_id, action, details, prev_hash, hash)
         VALUES ($1, $2, $3, $4, $5, $6)"
    )
    .bind(Uuid::new_v4()).bind(task_id).bind(action)
    .bind(details).bind(prev_hash).bind(hash)
    .execute(pool).await?;

    Ok(())
}
