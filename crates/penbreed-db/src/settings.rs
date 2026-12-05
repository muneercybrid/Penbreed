use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn get(pool: &PgPool, key: &str) -> sqlx::Result<Option<Value>> {
    let row: Option<(Value,)> =
        sqlx::query_as("SELECT value FROM application_settings WHERE key = $1")
            .bind(key)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|r| r.0))
}

pub async fn set(pool: &PgPool, key: &str, value: &Value) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO application_settings (id, key, value)
         VALUES ($1, $2, $3)
         ON CONFLICT (key) DO UPDATE
           SET value = EXCLUDED.value, updated_at = now()",
    )
    .bind(Uuid::new_v4())
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}
