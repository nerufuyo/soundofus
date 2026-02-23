use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    body::Body,
    http::{Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tokio::sync::Mutex;

// ---------------------------------------------------------------------------
// In-memory IP-based rate limiter
// ---------------------------------------------------------------------------

/// Tracks (window_start, request_count) per IP.
#[derive(Clone)]
pub struct RateLimiter {
    state: Arc<Mutex<HashMap<String, (Instant, u64)>>>,
    max_requests: u64,
    window: Duration,
}

impl RateLimiter {
    pub fn new(max_requests: u64, window: Duration) -> Self {
        Self {
            state: Arc::new(Mutex::new(HashMap::new())),
            max_requests,
            window,
        }
    }

    /// Returns `true` if the request is allowed.
    pub async fn check(&self, ip: &str) -> bool {
        let mut map = self.state.lock().await;
        let entry = map
            .entry(ip.to_string())
            .or_insert_with(|| (Instant::now(), 0));

        if entry.0.elapsed() > self.window {
            // Reset window
            *entry = (Instant::now(), 1);
            return true;
        }

        if entry.1 >= self.max_requests {
            return false;
        }

        entry.1 += 1;
        true
    }

    /// Periodically prune stale entries (call from background task).
    pub async fn cleanup(&self) {
        let mut map = self.state.lock().await;
        map.retain(|_, (start, _)| start.elapsed() <= self.window * 2);
    }
}

// ---------------------------------------------------------------------------
// Axum middleware function
// ---------------------------------------------------------------------------

/// Rate-limiting middleware. Extracts client IP from X-Forwarded-For or
/// falls back to "unknown" (ConnectInfo is used in handlers instead).
pub async fn rate_limit_middleware(
    axum::extract::State(limiter): axum::extract::State<RateLimiter>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let ip = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| {
            req.extensions()
                .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
                .map(|ci| ci.0.ip().to_string())
                .unwrap_or_else(|| "unknown".into())
        });

    if !limiter.check(&ip).await {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            "Rate limit exceeded. Please try again shortly.",
        )
            .into_response();
    }

    next.run(req).await
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Extract client IP from request, checking X-Forwarded-For first.
pub fn client_ip(headers: &axum::http::HeaderMap, addr: &std::net::SocketAddr) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| addr.ip().to_string())
}
