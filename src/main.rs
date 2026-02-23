mod db;
mod error;
mod handlers;
mod models;
mod routes;

use std::{net::SocketAddr, sync::Arc, time::Duration};

use tokio::sync::Mutex;
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

// ---------------------------------------------------------------------------
// Simple in-memory rate limiter
// ---------------------------------------------------------------------------

/// Very simple sliding-window rate limiter state.
/// In production you would use Redis or a proper middleware crate.
#[derive(Clone)]
struct RateLimiterState {
    /// (timestamp, count) — resets every `window` seconds.
    inner: Arc<Mutex<(std::time::Instant, u64)>>,
    max_requests: u64,
    window: Duration,
}

impl RateLimiterState {
    fn new(max_requests: u64, window: Duration) -> Self {
        Self {
            inner: Arc::new(Mutex::new((std::time::Instant::now(), 0))),
            max_requests,
            window,
        }
    }

    async fn check(&self) -> bool {
        let mut guard = self.inner.lock().await;
        let (ref mut start, ref mut count) = *guard;

        if start.elapsed() > self.window {
            *start = std::time::Instant::now();
            *count = 1;
            return true;
        }

        if *count >= self.max_requests {
            return false;
        }

        *count += 1;
        true
    }
}

/// Axum middleware layer for rate limiting.
async fn rate_limit_middleware(
    axum::extract::State(limiter): axum::extract::State<RateLimiterState>,
    req: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> axum::response::Response {
    if !limiter.check().await {
        return (
            axum::http::StatusCode::TOO_MANY_REQUESTS,
            "Rate limit exceeded. Please try again shortly.",
        )
            .into_response();
    }
    next.run(req).await
}

use axum::response::IntoResponse;

#[tokio::main]
async fn main() {
    // Load .env (silently ignore if missing, e.g. in production)
    let _ = dotenvy::dotenv();

    // Tracing / logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "soundofus=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Configuration
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".into())
        .parse()
        .expect("PORT must be a valid u16");

    // Database
    let pool = db::create_pool(&database_url)
        .await
        .expect("Failed to connect to database");

    // Run migrations on startup
    db::run_migrations(&pool)
        .await
        .expect("Failed to run database migrations");

    tracing::info!("Database connected and migrations applied");

    // Rate limiter: 100 requests per 60 seconds (global)
    let limiter = RateLimiterState::new(100, Duration::from_secs(60));

    // Build router with middleware
    let app = routes::create_router(pool)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(axum::middleware::from_fn_with_state(
                    limiter.clone(),
                    rate_limit_middleware,
                )),
        );

    // Bind and serve
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("Listening on http://{addr}");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind address");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}
