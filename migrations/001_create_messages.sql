-- Sound of Us - Database Schema
-- Run this migration against your PostgreSQL database

-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Messages table
CREATE TABLE IF NOT EXISTS messages (
    id          UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    sender_name VARCHAR(100),
    receiver_name VARCHAR(100) NOT NULL,
    message     TEXT NOT NULL CHECK (char_length(message) <= 1000),
    song_url    TEXT NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index on created_at for time-based queries / cleanup jobs
CREATE INDEX IF NOT EXISTS idx_messages_created_at ON messages (created_at DESC);

-- Optional: index for potential future lookup by receiver
-- CREATE INDEX IF NOT EXISTS idx_messages_receiver ON messages (receiver_name);
