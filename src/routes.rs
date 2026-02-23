use axum::{
    routing::{get, post},
    Router,
};
use sqlx::PgPool;
use tower_http::services::ServeDir;

use crate::handlers;

/// Build the application router with all routes and middleware.
pub fn create_router(pool: PgPool) -> Router {
    Router::new()
        // Application routes
        .route("/", get(handlers::index))
        .route("/create", post(handlers::create_message))
        .route("/m/{id}", get(handlers::view_message))
        // Serve static files from ./static
        .nest_service("/static", ServeDir::new("static"))
        // Fallback 404
        .fallback(handlers::not_found)
        // Shared state
        .with_state(pool)
}
