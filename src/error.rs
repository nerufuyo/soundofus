use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use thiserror::Error;

/// Unified application error type with proper HTTP status mapping.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("This message has expired.")]
    Expired,

    #[error("Password required.")]
    Unauthorized,

    #[error("Too many requests.")]
    RateLimited,

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, heading, detail) = match &self {
            AppError::Validation(msg) => (
                StatusCode::BAD_REQUEST,
                "Bad Request",
                msg.as_str(),
            ),
            AppError::NotFound(msg) => (
                StatusCode::NOT_FOUND,
                "Not Found",
                msg.as_str(),
            ),
            AppError::Expired => (
                StatusCode::GONE,
                "Gone",
                "This message has expired and is no longer available.",
            ),
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
                "A password is required to view this message.",
            ),
            AppError::RateLimited => (
                StatusCode::TOO_MANY_REQUESTS,
                "Too Many Requests",
                "You're doing that too often. Please wait a bit.",
            ),
            AppError::Database(err) => {
                tracing::error!("Database error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Server Error",
                    "Something went wrong. Please try again later.",
                )
            }
            AppError::Internal(msg) => {
                tracing::error!("Internal error: {}", msg);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Server Error",
                    "Something went wrong. Please try again later.",
                )
            }
        };

        let body = error_page(status, heading, detail);
        (status, Html(body)).into_response()
    }
}

fn error_page(status: StatusCode, heading: &str, detail: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{code} — {heading}</title>
<style>
*{{margin:0;padding:0;box-sizing:border-box}}
body{{font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;
background:linear-gradient(135deg,#0f0c29,#302b63,#24243e);color:#fff;
min-height:100vh;display:flex;align-items:center;justify-content:center}}
.e{{text-align:center;padding:2rem}}
.code{{font-size:6rem;font-weight:700;opacity:.25}}
h2{{font-size:1.5rem;margin:.5rem 0}}
p{{color:#aaa;margin-top:.5rem}}
a{{display:inline-block;margin-top:1.5rem;padding:.65rem 1.8rem;background:#6c63ff;
color:#fff;text-decoration:none;border-radius:8px;transition:background .2s}}
a:hover{{background:#5a52d5}}
</style>
</head>
<body>
<div class="e">
<div class="code">{code}</div>
<h2>{heading}</h2>
<p>{detail}</p>
<a href="/">Go Home</a>
</div>
</body>
</html>"#,
        code = status.as_u16(),
        heading = html_escape(heading),
        detail = html_escape(detail),
    )
}

/// Basic HTML escaping for error messages injected into markup.
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}
