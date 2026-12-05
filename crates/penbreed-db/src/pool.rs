use std::time::Duration;

use sqlx::postgres::{PgPool, PgPoolOptions};
use penbreed_core::{PenbreedError, Result};

pub async fn connect(database_url: &str) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await?;

    sqlx::migrate!("../../migrations").run(&pool).await?;
    Ok(pool)
}

pub fn database_url_from_env() -> Result<String> {
    std::env::var("PENBREED_DB_URL").map_err(|_| {
        PenbreedError::Config(
            "PENBREED_DB_URL is not set. Example:\n  \
             export PENBREED_DB_URL='postgresql://penbreed:PASSWORD@localhost/penbreed'"
                .to_string(),
        )
    })
}
