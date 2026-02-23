use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

// ---------------------------------------------------------------------------
// Database row
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Message {
    pub id: Uuid,
    pub message: String,
    pub song_url: String,
    pub song_platform: String,
    pub theme: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub password_hash: Option<String>,
    pub views: i32,
    pub created_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Message {
    /// Check whether this message is still accessible.
    pub fn is_expired(&self) -> bool {
        if let Some(exp) = self.expires_at {
            exp < Utc::now()
        } else {
            false
        }
    }

    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }

    pub fn is_password_protected(&self) -> bool {
        self.password_hash.is_some()
    }
}

// ---------------------------------------------------------------------------
// Form inputs
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct CreateMessageForm {
    pub message: String,
    pub song_url: String,
    /// "24h" | "7d" | "30d" | "none"
    pub expiration: Option<String>,
    /// Theme key: "dark" | "sunset" | "ocean" | "rose"
    pub theme: Option<String>,
    /// Optional plaintext password
    pub password: Option<String>,
}

/// Validated, ready-to-insert payload.
#[derive(Debug)]
pub struct ValidatedMessage {
    pub message: String,
    pub song_url: String,
    pub song_platform: String,
    pub theme: String,
    pub expires_at: Option<DateTime<Utc>>,
    /// Already hashed if present.
    pub password_hash: Option<String>,
}

const VALID_THEMES: &[&str] = &["dark", "sunset", "ocean", "rose"];

impl CreateMessageForm {
    pub fn validate(self) -> Result<ValidatedMessage, AppError> {
        let message = self.message.trim().to_string();
        let song_url = self.song_url.trim().to_string();

        // Message validation
        if message.is_empty() {
            return Err(AppError::Validation("Message is required.".into()));
        }
        if message.len() > 1000 {
            return Err(AppError::Validation(
                "Message must be 1000 characters or fewer.".into(),
            ));
        }

        // URL validation
        if song_url.is_empty() {
            return Err(AppError::Validation("Song URL is required.".into()));
        }
        url::Url::parse(&song_url)
            .map_err(|_| AppError::Validation("Song URL is not a valid URL.".into()))?;

        // Detect platform
        let song_platform = detect_platform(&song_url);

        // Theme
        let theme = self
            .theme
            .as_deref()
            .unwrap_or("dark")
            .trim()
            .to_lowercase();
        let theme = if VALID_THEMES.contains(&theme.as_str()) {
            theme
        } else {
            "dark".to_string()
        };

        // Expiration
        let expires_at = match self.expiration.as_deref() {
            Some("24h") => Some(Utc::now() + chrono::Duration::hours(24)),
            Some("7d") => Some(Utc::now() + chrono::Duration::days(7)),
            Some("30d") => Some(Utc::now() + chrono::Duration::days(30)),
            _ => None, // "none" or anything else → never expires
        };

        // Password — hash with Argon2 if provided
        let password_trimmed = self
            .password
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let password_hash = match password_trimmed {
            Some(pw) => Some(hash_password(pw)?),
            None => None,
        };

        Ok(ValidatedMessage {
            message,
            song_url,
            song_platform,
            theme,
            expires_at,
            password_hash,
        })
    }
}

/// Form for the password unlock page.
#[derive(Debug, Deserialize)]
pub struct PasswordForm {
    pub password: String,
}

// ---------------------------------------------------------------------------
// Password hashing (Argon2)
// ---------------------------------------------------------------------------

pub fn hash_password(password: &str) -> Result<String, AppError> {
    use argon2::{
        password_hash::{rand_core::OsRng, SaltString},
        Argon2, PasswordHasher,
    };

    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| AppError::Internal(format!("Password hashing failed: {e}")))?;
    Ok(hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    use argon2::{
        password_hash::PasswordHash, Argon2, PasswordVerifier,
    };

    let parsed = PasswordHash::new(hash)
        .map_err(|e| AppError::Internal(format!("Invalid password hash: {e}")))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

// ---------------------------------------------------------------------------
// Platform & embed helpers
// ---------------------------------------------------------------------------

/// Detect the music platform from the URL.
pub fn detect_platform(url: &str) -> String {
    if url.contains("spotify.com") {
        "spotify".into()
    } else if url.contains("youtube.com") || url.contains("youtu.be") {
        "youtube".into()
    } else {
        "other".into()
    }
}

/// Convert a Spotify or YouTube link into its embeddable equivalent.
pub fn to_embed_url(raw: &str) -> String {
    // Spotify → embed
    if let Some(path) = raw
        .strip_prefix("https://open.spotify.com/")
        .or_else(|| raw.strip_prefix("http://open.spotify.com/"))
    {
        let path_clean = path.split('?').next().unwrap_or(path);
        return format!("https://open.spotify.com/embed/{path_clean}");
    }

    // YouTube → embed
    if let Some(video_id) = extract_youtube_id(raw) {
        return format!("https://www.youtube.com/embed/{video_id}");
    }

    raw.to_string()
}

fn extract_youtube_id(url: &str) -> Option<&str> {
    // watch?v=ID
    if let Some(pos) = url.find("v=") {
        let id = &url[pos + 2..];
        let id = id.split('&').next().unwrap_or(id);
        if !id.is_empty() {
            return Some(id);
        }
    }
    // youtu.be/ID
    if let Some(pos) = url.find("youtu.be/") {
        let id = &url[pos + 9..];
        let id = id.split(['?', '&']).next().unwrap_or(id);
        if !id.is_empty() {
            return Some(id);
        }
    }
    // already embed
    if let Some(pos) = url.find("/embed/") {
        let id = &url[pos + 7..];
        let id = id.split('?').next().unwrap_or(id);
        if !id.is_empty() {
            return Some(id);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spotify_embed() {
        assert_eq!(
            to_embed_url("https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC?si=abc"),
            "https://open.spotify.com/embed/track/4uLU6hMCjMI75M1A2tKUQC"
        );
    }

    #[test]
    fn youtube_watch() {
        assert_eq!(
            to_embed_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ"),
            "https://www.youtube.com/embed/dQw4w9WgXcQ"
        );
    }

    #[test]
    fn youtube_short() {
        assert_eq!(
            to_embed_url("https://youtu.be/dQw4w9WgXcQ"),
            "https://www.youtube.com/embed/dQw4w9WgXcQ"
        );
    }

    #[test]
    fn platform_detection() {
        assert_eq!(detect_platform("https://open.spotify.com/track/abc"), "spotify");
        assert_eq!(detect_platform("https://youtu.be/abc"), "youtube");
        assert_eq!(detect_platform("https://soundcloud.com/x"), "other");
    }

    #[test]
    fn password_round_trip() {
        let hash = hash_password("secret123").unwrap();
        assert!(verify_password("secret123", &hash).unwrap());
        assert!(!verify_password("wrong", &hash).unwrap());
    }
}
