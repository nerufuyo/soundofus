use axum::{
    routing::{get, post},
    Router,
};
use sqlx::PgPool;
use tower_http::services::ServeDir;

use crate::handlers;

/// Build the full application router.
pub fn create_router(pool: PgPool) -> Router {
    Router::new()
        .route("/", get(handlers::index))
        .route("/create", post(handlers::create_message))
        .route("/m/{id}", get(handlers::view_message))
        .route("/m/{id}/unlock", post(handlers::unlock_message))
        .nest_service("/static", ServeDir::new("static"))
        .fallback(handlers::not_found)
        .with_state(pool)
}
