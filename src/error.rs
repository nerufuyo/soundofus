use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use thiserror::Error;

/// Unified application error type.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Internal server error: {0}")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, body) = match &self {
            AppError::Validation(msg) => (
                StatusCode::BAD_REQUEST,
                error_page(StatusCode::BAD_REQUEST, msg),
            ),
            AppError::NotFound(msg) => (
                StatusCode::NOT_FOUND,
                error_page(StatusCode::NOT_FOUND, msg),
            ),
            AppError::Database(err) => {
                tracing::error!("Database error: {:?}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    error_page(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "Something went wrong. Please try again later.",
                    ),
                )
            }
            AppError::Internal(msg) => {
                tracing::error!("Internal error: {}", msg);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    error_page(StatusCode::INTERNAL_SERVER_ERROR, msg),
                )
            }
        };

        (status, Html(body)).into_response()
    }
}

fn error_page(status: StatusCode, message: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Error {code}</title>
    <style>
        * {{ margin: 0; padding: 0; box-sizing: border-box; }}
        body {{
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: linear-gradient(135deg, #0f0c29, #302b63, #24243e);
            color: #fff;
            min-height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
        }}
        .error-container {{
            text-align: center;
            padding: 2rem;
        }}
        .error-code {{
            font-size: 6rem;
            font-weight: 700;
            opacity: 0.3;
        }}
        .error-message {{
            font-size: 1.25rem;
            margin-top: 1rem;
            color: #ccc;
        }}
        a {{
            display: inline-block;
            margin-top: 2rem;
            padding: 0.75rem 2rem;
            background: #6c63ff;
            color: #fff;
            text-decoration: none;
            border-radius: 8px;
            transition: background 0.2s;
        }}
        a:hover {{ background: #5a52d5; }}
    </style>
</head>
<body>
    <div class="error-container">
        <div class="error-code">{code}</div>
        <div class="error-message">{message}</div>
        <a href="/">Go Home</a>
    </div>
</body>
</html>"#,
        code = status.as_u16(),
        message = html_escape(message),
    )
}

/// Basic HTML escaping for error messages.
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}
