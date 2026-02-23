-- Sound of Us v2 — Anonymous Music Messages
-- Run against PostgreSQL 14+

CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Drop old table if migrating from v1
DROP TABLE IF EXISTS messages CASCADE;

-- Main messages table
CREATE TABLE messages (
    id              UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    message         TEXT        NOT NULL CHECK (char_length(message) <= 1000),
    song_url        TEXT        NOT NULL,
    song_platform   TEXT        NOT NULL DEFAULT 'unknown',
    theme           TEXT        NOT NULL DEFAULT 'dark',
    expires_at      TIMESTAMPTZ     NULL,
    password_hash   TEXT            NULL,
    views           INTEGER     NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at      TIMESTAMPTZ     NULL
);

CREATE INDEX idx_messages_expires_at ON messages (expires_at)
    WHERE expires_at IS NOT NULL AND deleted_at IS NULL;

CREATE INDEX idx_messages_created_at ON messages (created_at DESC);

-- View-tracking table (unique IP per message)
CREATE TABLE message_views (
    id          SERIAL      PRIMARY KEY,
    message_id  UUID        NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    ip_address  TEXT        NOT NULL,
    viewed_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_message_views_message_id ON message_views (message_id);
CREATE UNIQUE INDEX idx_message_views_unique ON message_views (message_id, ip_address);
