use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

// ---------------------------------------------------------------------------
// Database model
// ---------------------------------------------------------------------------

/// Row returned from the database.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Message {
    pub id: Uuid,
    pub sender_name: Option<String>,
    pub receiver_name: String,
    pub message: String,
    pub song_url: String,
    pub created_at: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// Form input
// ---------------------------------------------------------------------------

/// Data submitted by the HTML form on `POST /create`.
#[derive(Debug, Deserialize)]
pub struct CreateMessageForm {
    pub sender_name: Option<String>,
    pub receiver_name: String,
    pub message: String,
    pub song_url: String,
}

impl CreateMessageForm {
    /// Trim whitespace & validate all fields. Returns a validated copy.
    pub fn validate(self) -> Result<ValidatedMessage, AppError> {
        let sender_name = self.sender_name.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let receiver_name = self.receiver_name.trim().to_string();
        let message = self.message.trim().to_string();
        let song_url = self.song_url.trim().to_string();

        if receiver_name.is_empty() {
            return Err(AppError::Validation("Receiver name is required.".into()));
        }
        if receiver_name.len() > 100 {
            return Err(AppError::Validation(
                "Receiver name must be 100 characters or fewer.".into(),
            ));
        }
        if let Some(ref name) = sender_name {
            if name.len() > 100 {
                return Err(AppError::Validation(
                    "Sender name must be 100 characters or fewer.".into(),
                ));
            }
        }
        if message.is_empty() {
            return Err(AppError::Validation("Message is required.".into()));
        }
        if message.len() > 1000 {
            return Err(AppError::Validation(
                "Message must be 1000 characters or fewer.".into(),
            ));
        }
        if song_url.is_empty() {
            return Err(AppError::Validation("Song URL is required.".into()));
        }

        // Validate URL format
        url::Url::parse(&song_url).map_err(|_| {
            AppError::Validation("Song URL is not a valid URL.".into())
        })?;

        Ok(ValidatedMessage {
            sender_name,
            receiver_name,
            message,
            song_url,
        })
    }
}

/// A message that has passed validation and is ready for insertion.
#[derive(Debug)]
pub struct ValidatedMessage {
    pub sender_name: Option<String>,
    pub receiver_name: String,
    pub message: String,
    pub song_url: String,
}

// ---------------------------------------------------------------------------
// Embed URL helpers
// ---------------------------------------------------------------------------

/// Convert a Spotify or YouTube link into its embeddable equivalent.
/// Falls back to the original URL if no pattern matches.
pub fn to_embed_url(raw: &str) -> String {
    // Spotify: https://open.spotify.com/track/XXXX  → embed
    if let Some(path) = raw
        .strip_prefix("https://open.spotify.com/")
        .or_else(|| raw.strip_prefix("http://open.spotify.com/"))
    {
        // Remove query params for a clean embed
        let path_clean = path.split('?').next().unwrap_or(path);
        return format!("https://open.spotify.com/embed/{path_clean}");
    }

    // YouTube: various formats → embed
    if let Some(video_id) = extract_youtube_id(raw) {
        return format!("https://www.youtube.com/embed/{video_id}");
    }

    // Fallback – return as-is
    raw.to_string()
}

/// Extract a YouTube video ID from common URL patterns.
fn extract_youtube_id(url: &str) -> Option<&str> {
    // https://www.youtube.com/watch?v=VIDEO_ID
    if let Some(pos) = url.find("v=") {
        let id_start = pos + 2;
        let id = &url[id_start..];
        let id = id.split('&').next().unwrap_or(id);
        if !id.is_empty() {
            return Some(id);
        }
    }
    // https://youtu.be/VIDEO_ID
    if url.contains("youtu.be/") {
        if let Some(pos) = url.find("youtu.be/") {
            let id_start = pos + 9;
            let id = &url[id_start..];
            let id = id.split('?').next().unwrap_or(id);
            let id = id.split('&').next().unwrap_or(id);
            if !id.is_empty() {
                return Some(id);
            }
        }
    }
    // https://www.youtube.com/embed/VIDEO_ID (already embed)
    if url.contains("youtube.com/embed/") {
        if let Some(pos) = url.find("/embed/") {
            let id_start = pos + 7;
            let id = &url[id_start..];
            let id = id.split('?').next().unwrap_or(id);
            if !id.is_empty() {
                return Some(id);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spotify_embed() {
        let url = "https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC?si=abc";
        assert_eq!(
            to_embed_url(url),
            "https://open.spotify.com/embed/track/4uLU6hMCjMI75M1A2tKUQC"
        );
    }

    #[test]
    fn youtube_watch_embed() {
        let url = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";
        assert_eq!(
            to_embed_url(url),
            "https://www.youtube.com/embed/dQw4w9WgXcQ"
        );
    }

    #[test]
    fn youtube_short_embed() {
        let url = "https://youtu.be/dQw4w9WgXcQ";
        assert_eq!(
            to_embed_url(url),
            "https://www.youtube.com/embed/dQw4w9WgXcQ"
        );
    }

    #[test]
    fn unknown_url_passthrough() {
        let url = "https://soundcloud.com/some-track";
        assert_eq!(to_embed_url(url), url);
    }
}
