use askama::Template;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::db;
use crate::error::AppError;
use crate::models::{to_embed_url, CreateMessageForm};

// ---------------------------------------------------------------------------
// Templates
// ---------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate;

#[derive(Template)]
#[template(path = "message.html")]
struct MessageTemplate {
    receiver_name: String,
    sender_name: String,
    message: String,
    embed_url: String,
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// GET / — serve the homepage form.
pub async fn index() -> impl IntoResponse {
    IndexTemplate
}

/// POST /create — validate input, store message, redirect to /m/{uuid}.
pub async fn create_message(
    State(pool): State<PgPool>,
    Form(form): Form<CreateMessageForm>,
) -> Result<Response, AppError> {
    let validated = form.validate()?;
    let id = db::insert_message(&pool, &validated).await?;
    Ok(Redirect::to(&format!("/m/{id}")).into_response())
}

/// GET /m/:id — view a specific message.
pub async fn view_message(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    let msg = db::get_message_by_id(&pool, id).await?;

    let template = MessageTemplate {
        receiver_name: msg.receiver_name,
        sender_name: msg.sender_name.unwrap_or_else(|| "Someone".into()),
        message: msg.message,
        embed_url: to_embed_url(&msg.song_url),
    };

    Ok(template)
}

/// Fallback 404 handler.
pub async fn not_found() -> impl IntoResponse {
    let body = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>404 — Not Found</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: linear-gradient(135deg, #0f0c29, #302b63, #24243e);
            color: #fff; min-height: 100vh;
            display: flex; align-items: center; justify-content: center;
        }
        .c { text-align: center; padding: 2rem; }
        h1 { font-size: 6rem; opacity: 0.3; }
        p { font-size: 1.25rem; color: #ccc; margin-top: 1rem; }
        a {
            display: inline-block; margin-top: 2rem; padding: 0.75rem 2rem;
            background: #6c63ff; color: #fff; text-decoration: none;
            border-radius: 8px; transition: background 0.2s;
        }
        a:hover { background: #5a52d5; }
    </style>
</head>
<body>
    <div class="c">
        <h1>404</h1>
        <p>Oops — that page doesn't exist.</p>
        <a href="/">Go Home</a>
    </div>
</body>
</html>"#;

    (StatusCode::NOT_FOUND, Html(body))
}
