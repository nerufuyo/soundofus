use sqlx::PgPool;
use std::time::Duration;

/// Background worker that runs periodically to clean up expired messages.
pub fn spawn_cleanup_worker(pool: PgPool) {
    tokio::spawn(async move {
        let interval = Duration::from_secs(24 * 60 * 60); // 24 hours
        loop {
            tokio::time::sleep(interval).await;

            tracing::info!("Cleanup worker: scanning for expired messages…");

            match crate::db::soft_delete_expired(&pool).await {
                Ok(count) => {
                    if count > 0 {
                        tracing::info!("Cleanup worker: soft-deleted {count} expired message(s).");
                    } else {
                        tracing::info!("Cleanup worker: no expired messages found.");
                    }
                }
                Err(e) => {
                    tracing::error!("Cleanup worker error: {e}");
                }
            }
        }
    });
}
