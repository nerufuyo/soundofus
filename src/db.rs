use chrono::Utc;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{Message, ValidatedMessage};

// ---------------------------------------------------------------------------
// Pool & migrations
// ---------------------------------------------------------------------------

/// Create a PostgreSQL connection pool.
pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await
}

/// Run the migration SQL to set up / update the schema.
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::Error> {
    let sql = include_str!("../migrations/002_anonymous_messages.sql");
    sqlx::raw_sql(sql).execute(pool).await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Queries
// ---------------------------------------------------------------------------

/// Insert a new anonymous message. Returns its UUID.
pub async fn insert_message(pool: &PgPool, msg: &ValidatedMessage) -> Result<Uuid, AppError> {
    let id = Uuid::new_v4();

    sqlx::query(
        r#"
        INSERT INTO messages (id, message, song_url, song_platform, theme, expires_at, password_hash)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        "#,
    )
    .bind(id)
    .bind(&msg.message)
    .bind(&msg.song_url)
    .bind(&msg.song_platform)
    .bind(&msg.theme)
    .bind(msg.expires_at)
    .bind(&msg.password_hash)
    .execute(pool)
    .await?;

    Ok(id)
}

/// Fetch a message by UUID (only if not soft-deleted).
pub async fn get_message_by_id(pool: &PgPool, id: Uuid) -> Result<Message, AppError> {
    let msg: Message = sqlx::query_as(
        r#"
        SELECT id, message, song_url, song_platform, theme,
               expires_at, password_hash, views, created_at, deleted_at
        FROM messages
        WHERE id = $1 AND deleted_at IS NULL
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Message not found.".into()))?;

    Ok(msg)
}

/// Record a view from a given IP address.
/// Uses INSERT ... ON CONFLICT DO NOTHING for uniqueness.
/// Returns `true` if this was a new unique view.
pub async fn record_view(pool: &PgPool, message_id: Uuid, ip: &str) -> Result<bool, AppError> {
    let result = sqlx::query(
        r#"
        INSERT INTO message_views (message_id, ip_address)
        VALUES ($1, $2)
        ON CONFLICT (message_id, ip_address) DO NOTHING
        "#,
    )
    .bind(message_id)
    .bind(ip)
    .execute(pool)
    .await?;

    let is_new = result.rows_affected() > 0;

    if is_new {
        sqlx::query("UPDATE messages SET views = views + 1 WHERE id = $1")
            .bind(message_id)
            .execute(pool)
            .await?;
    }

    Ok(is_new)
}

/// Soft-delete all messages that have expired.
/// Returns number of rows affected.
pub async fn soft_delete_expired(pool: &PgPool) -> Result<u64, AppError> {
    let result = sqlx::query(
        r#"
        UPDATE messages
        SET deleted_at = $1
        WHERE expires_at IS NOT NULL
          AND expires_at < $1
          AND deleted_at IS NULL
        "#,
    )
    .bind(Utc::now())
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

// ---------------------------------------------------------------------------
// Rate-limit helper: count recent creations from an IP
// ---------------------------------------------------------------------------

/// Count how many messages were created from this IP in the last N seconds.
/// We piggy-back on message_views (the creator's first view).
/// For a cleaner solution a dedicated table would be used, but this is
/// lightweight for an MVP.
pub async fn count_recent_creates_by_ip(
    pool: &PgPool,
    ip: &str,
    window_secs: i64,
) -> Result<i64, AppError> {
    let since = Utc::now() - chrono::Duration::seconds(window_secs);
    let row: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM message_views
        WHERE ip_address = $1 AND viewed_at >= $2
        "#,
    )
    .bind(ip)
    .bind(since)
    .fetch_one(pool)
    .await?;

    Ok(row.0)
}
