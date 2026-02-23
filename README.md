# Sound of Us 🎵

A production-ready Rust backend for sharing songs with personalized messages — similar to [SendTheSong](https://sendthesong.xyz).

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Language | Rust (stable) |
| Web framework | Axum 0.8 |
| Async runtime | Tokio |
| Database | PostgreSQL + SQLx |
| Templating | Askama (auto-escaping) |
| Middleware | Tower HTTP (trace, compression, rate limiting) |

## Project Structure

```
soundofus/
├── Cargo.toml
├── .env.example
├── migrations/
│   └── 001_create_messages.sql
├── src/
│   ├── main.rs          # Entrypoint, middleware, server
│   ├── routes.rs        # Router definition
│   ├── handlers.rs      # Request handlers
│   ├── models.rs        # Structs, validation, embed helpers
│   ├── db.rs            # Connection pool & queries
│   └── error.rs         # Unified error type
├── templates/
│   ├── index.html       # Homepage form
│   └── message.html     # Message view page
└── static/              # Static assets (CSS, JS, images)
```

## Prerequisites

- **Rust** (stable) — [Install](https://rustup.rs/)
- **PostgreSQL** 14+ running locally or remotely

## Getting Started

### 1. Clone and configure

```bash
git clone <repo-url> && cd soundofus
cp .env.example .env
# Edit .env with your database credentials
```

### 2. Create the database

```bash
createdb soundofus
```

### 3. Run migrations

The application runs the migration automatically on startup. To run it manually:

```bash
psql -d soundofus -f migrations/001_create_messages.sql
```

### 4. Run in development

```bash
cargo run
```

The server starts on `http://localhost:3000` (or the `PORT` in your `.env`).

### 5. Test it

1. Open `http://localhost:3000` in a browser.
2. Fill out the form and submit.
3. You'll be redirected to `/m/{uuid}` with your message and embedded song.

## Production Build

```bash
cargo build --release
```

The optimized binary is at `target/release/soundofus` (or `soundofus.exe` on Windows).

Run it:

```bash
DATABASE_URL=postgres://user:pass@host/soundofus PORT=8080 ./target/release/soundofus
```

## Environment Variables

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `DATABASE_URL` | Yes | — | PostgreSQL connection string |
| `PORT` | No | `3000` | HTTP listen port |
| `RUST_LOG` | No | `soundofus=debug,tower_http=debug` | Tracing filter |

## API Routes

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/` | Homepage form |
| `POST` | `/create` | Create a message (form submit) |
| `GET` | `/m/{uuid}` | View a message |
| `GET` | `/static/*` | Static file serving |

## Security Features

- **Input validation** — length limits, required fields, URL parsing
- **SQL injection prevention** — parameterized queries via SQLx
- **HTML auto-escaping** — Askama templates escape by default
- **Rate limiting** — in-memory global rate limiter (100 req/min)
- **Compression** — gzip response compression
- **Tracing** — structured request/response logging

## License

MIT
