use std::net::SocketAddr;

use askama::Template;
use axum::{
    extract::{ConnectInfo, Path, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::db;
use crate::error::AppError;
use crate::middleware::client_ip;
use crate::models::{to_embed_url, CreateMessageForm, PasswordForm};

// ---------------------------------------------------------------------------
// Askama templates
// ---------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate;

#[derive(Template)]
#[template(path = "message.html")]
struct MessageTemplate {
    message: String,
    embed_url: String,
    platform: String,
    theme: String,
    views: i32,
}

#[derive(Template)]
#[template(path = "password.html")]
struct PasswordTemplate {
    id: String,
    error: Option<String>,
}

// ---------------------------------------------------------------------------
// GET /
// ---------------------------------------------------------------------------

pub async fn index() -> Result<impl IntoResponse, AppError> {
    let html = IndexTemplate
        .render()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Html(html))
}

// ---------------------------------------------------------------------------
// POST /create
// ---------------------------------------------------------------------------

pub async fn create_message(
    State(pool): State<PgPool>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Form(form): Form<CreateMessageForm>,
) -> Result<Response, AppError> {
    let ip = client_ip(&headers, &addr);

    // Per-IP creation rate limit: max 5 per hour
    let recent = db::count_recent_creates_by_ip(&pool, &ip, 3600).await?;
    if recent >= 5 {
        return Err(AppError::RateLimited);
    }

    let validated = form.validate()?;
    let id = db::insert_message(&pool, &validated).await?;

    // Record the creator's "view" so we have an IP record for rate limiting
    let _ = db::record_view(&pool, id, &ip).await;

    Ok(Redirect::to(&format!("/m/{id}")).into_response())
}

// ---------------------------------------------------------------------------
// GET /m/:id
// ---------------------------------------------------------------------------

pub async fn view_message(
    State(pool): State<PgPool>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Response, AppError> {
    let msg = db::get_message_by_id(&pool, id).await?;

    // Expired?
    if msg.is_expired() || msg.is_deleted() {
        return Err(AppError::Expired);
    }

    // Password protected? → show password form
    if msg.is_password_protected() {
        let tmpl = PasswordTemplate {
            id: id.to_string(),
            error: None,
        };
        let html = tmpl
            .render()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        return Ok(Html(html).into_response());
    }

    // Track view
    let ip = client_ip(&headers, &addr);
    let _ = db::record_view(&pool, id, &ip).await;

    // Render
    let tmpl = MessageTemplate {
        message: msg.message,
        embed_url: to_embed_url(&msg.song_url),
        platform: msg.song_platform,
        theme: msg.theme,
        views: msg.views,
    };
    let html = tmpl
        .render()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Html(html).into_response())
}

// ---------------------------------------------------------------------------
// POST /m/:id/unlock
// ---------------------------------------------------------------------------

pub async fn unlock_message(
    State(pool): State<PgPool>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Form(form): Form<PasswordForm>,
) -> Result<Response, AppError> {
    let msg = db::get_message_by_id(&pool, id).await?;

    if msg.is_expired() || msg.is_deleted() {
        return Err(AppError::Expired);
    }

    let hash = msg
        .password_hash
        .as_deref()
        .ok_or(AppError::Internal("No password hash found.".into()))?;

    let valid = crate::models::verify_password(&form.password, hash)?;

    if !valid {
        // Re-render password form with error
        let tmpl = PasswordTemplate {
            id: id.to_string(),
            error: Some("Incorrect password. Try again.".into()),
        };
        let html = tmpl
            .render()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        return Ok(Html(html).into_response());
    }

    // Password correct — track view & render
    let ip = client_ip(&headers, &addr);
    let _ = db::record_view(&pool, id, &ip).await;

    let tmpl = MessageTemplate {
        message: msg.message,
        embed_url: to_embed_url(&msg.song_url),
        platform: msg.song_platform,
        theme: msg.theme,
        views: msg.views,
    };
    let html = tmpl
        .render()
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Html(html).into_response())
}

// ---------------------------------------------------------------------------
// Fallback 404
// ---------------------------------------------------------------------------

pub async fn not_found() -> impl IntoResponse {
    let body = r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>404</title>
<style>
*{margin:0;padding:0;box-sizing:border-box}
body{font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,sans-serif;
background:linear-gradient(135deg,#0f0c29,#302b63,#24243e);color:#fff;
min-height:100vh;display:flex;align-items:center;justify-content:center}
.c{text-align:center;padding:2rem}
h1{font-size:6rem;opacity:.25}p{color:#aaa;margin-top:.5rem}
a{display:inline-block;margin-top:1.5rem;padding:.65rem 1.8rem;background:#6c63ff;
color:#fff;text-decoration:none;border-radius:8px}a:hover{background:#5a52d5}
</style></head><body><div class="c">
<h1>404</h1><p>That page doesn't exist.</p><a href="/">Go Home</a>
</div></body></html>"#;

    (axum::http::StatusCode::NOT_FOUND, Html(body))
}
