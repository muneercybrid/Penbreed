use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Finding {
    pub id: Uuid,
    pub asset_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub tool_id: String,
    pub template_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub severity: String,
    pub cvss_score: Option<f64>,
    pub cve_id: Option<String>,
    pub host: String,
    pub matched_at: Option<String>,
    pub evidence: Option<String>,
    pub remediation: Option<String>,
    pub references_json: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
}

pub struct NewFinding<'a> {
    pub asset_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub tool_id: &'a str,
    pub template_id: Option<&'a str>,
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub severity: &'a str,
    pub cvss_score: Option<f64>,
    pub cve_id: Option<&'a str>,
    pub host: &'a str,
    pub matched_at: Option<&'a str>,
    pub evidence: Option<&'a str>,
    pub remediation: Option<&'a str>,
    pub references_json: Option<serde_json::Value>,
    pub raw_json: serde_json::Value,
}

/// Insert a finding. Deduplicates on (tool_id, template_id, host, matched_at).
/// If a duplicate exists, updates severity/evidence to the latest values.
pub async fn upsert(pool: &PgPool, f: NewFinding<'_>) -> sqlx::Result<Uuid> {
    let id = Uuid::new_v4();
    let row: (Uuid,) = sqlx::query_as(
        "INSERT INTO findings (
            id, asset_id, task_id, tool_id, template_id, title, description,
            severity, cvss_score, cve_id, host, matched_at, evidence,
            remediation, references_json, raw_json
         ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16)
         ON CONFLICT (tool_id, template_id, host, matched_at)
         WHERE template_id IS NOT NULL
         DO UPDATE SET
            severity = EXCLUDED.severity,
            evidence = EXCLUDED.evidence,
            raw_json = EXCLUDED.raw_json
         RETURNING id"
    )
    .bind(id)
    .bind(f.asset_id)
    .bind(f.task_id)
    .bind(f.tool_id)
    .bind(f.template_id)
    .bind(f.title)
    .bind(f.description)
    .bind(f.severity)
    .bind(f.cvss_score)
    .bind(f.cve_id)
    .bind(f.host)
    .bind(f.matched_at)
    .bind(f.evidence)
    .bind(f.remediation)
    .bind(f.references_json)
    .bind(f.raw_json)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

pub async fn list_recent(pool: &PgPool, limit: i64) -> sqlx::Result<Vec<Finding>> {
    sqlx::query_as::<_, Finding>(
        "SELECT id, asset_id, task_id, tool_id, template_id, title, description,
                severity, cvss_score::float8 AS cvss_score, cve_id, host, matched_at,
                evidence, remediation, references_json, created_at
         FROM findings ORDER BY
            CASE severity
                WHEN 'critical' THEN 1
                WHEN 'high' THEN 2
                WHEN 'medium' THEN 3
                WHEN 'low' THEN 4
                ELSE 5
            END, created_at DESC LIMIT $1"
    )
    .bind(limit).fetch_all(pool).await
}

pub async fn counts_by_severity(pool: &PgPool) -> sqlx::Result<Vec<(String, i64)>> {
    sqlx::query_as::<_, (String, i64)>(
        "SELECT severity, COUNT(*)::bigint FROM findings GROUP BY severity ORDER BY severity"
    ).fetch_all(pool).await
}
