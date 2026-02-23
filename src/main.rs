mod db;
mod error;
mod handlers;
mod middleware;
mod models;
mod routes;
mod worker;

use std::{net::SocketAddr, time::Duration};

use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::middleware::RateLimiter;

#[tokio::main]
async fn main() {
    // Load .env (ignore if missing — production may use real env vars)
    let _ = dotenvy::dotenv();

    // Tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "soundofus=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Config
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".into())
        .parse()
        .expect("PORT must be a valid u16");

    // Database pool
    let pool = db::create_pool(&database_url)
        .await
        .expect("Failed to connect to database");

    // Run migration
    db::run_migrations(&pool)
        .await
        .expect("Failed to run database migrations");

    tracing::info!("Database connected · migrations applied");

    // Spawn background cleanup worker
    worker::spawn_cleanup_worker(pool.clone());
    tracing::info!("Background cleanup worker started");

    // Global rate limiter: 60 requests per minute per IP
    let limiter = RateLimiter::new(60, Duration::from_secs(60));

    // Spawn periodic limiter cleanup every 5 min
    {
        let limiter_clone = limiter.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(300)).await;
                limiter_clone.cleanup().await;
            }
        });
    }

    // Build app
    let app = routes::create_router(pool)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(TimeoutLayer::new(Duration::from_secs(30)))
                .layer(axum::middleware::from_fn_with_state(
                    limiter,
                    middleware::rate_limit_middleware,
                )),
        );

    // Serve
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind address");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("Server error");
}
