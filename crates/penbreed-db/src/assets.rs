use sqlx::PgPool;
use uuid::Uuid;

pub async fn upsert_asset(pool: &PgPool, ip: &str, hostname: Option<&str>) -> sqlx::Result<Uuid> {
    let row: (Uuid,) = sqlx::query_as(
        "INSERT INTO assets (id, ip_address, hostname)
         VALUES ($1, $2, $3)
         ON CONFLICT (ip_address) DO UPDATE
         SET hostname = COALESCE(EXCLUDED.hostname, assets.hostname)
         RETURNING id"
    ).bind(Uuid::new_v4()).bind(ip).bind(hostname)
    .fetch_one(pool).await?;
    Ok(row.0)
}

pub async fn add_service(
    pool: &PgPool, asset_id: &Uuid, port: i32, protocol: &str, service: &str, version: &str
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO asset_services (id, asset_id, port, protocol, service, version)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (asset_id, port, protocol) DO UPDATE
         SET service = EXCLUDED.service, version = EXCLUDED.version"
    ).bind(Uuid::new_v4()).bind(asset_id)
     .bind(port).bind(protocol).bind(service).bind(version)
     .execute(pool).await?;
    Ok(())
}
