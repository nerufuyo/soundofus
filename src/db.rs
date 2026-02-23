use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{Message, ValidatedMessage};

/// Create a connection pool to PostgreSQL.
pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await
}

/// Run the migration SQL file to set up the schema.
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::Error> {
    let migration_sql = include_str!("../migrations/001_create_messages.sql");
    sqlx::raw_sql(migration_sql).execute(pool).await?;
    Ok(())
}

/// Insert a validated message and return its UUID.
pub async fn insert_message(pool: &PgPool, msg: &ValidatedMessage) -> Result<Uuid, AppError> {
    let id = Uuid::new_v4();

    sqlx::query(
        r#"
        INSERT INTO messages (id, sender_name, receiver_name, message, song_url)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(id)
    .bind(&msg.sender_name)
    .bind(&msg.receiver_name)
    .bind(&msg.message)
    .bind(&msg.song_url)
    .execute(pool)
    .await?;

    Ok(id)
}

/// Fetch a single message by its UUID.
pub async fn get_message_by_id(pool: &PgPool, id: Uuid) -> Result<Message, AppError> {
    let message: Message = sqlx::query_as(
        r#"
        SELECT id, sender_name, receiver_name, message, song_url, created_at
        FROM messages
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Message not found.".into()))?;

    Ok(message)
}
