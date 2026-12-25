<img src=".github/banner.jpg" alt="Sound of Us: send someone a song with an unsigned note" width="100%">

# Sound of Us

For when a song says it better than you can. Paste a link, write up to 1000 characters, and send the page to someone. They don't see who it's from unless you tell them.

**You choose**
- the song: Spotify and YouTube play on the page, anything else becomes a plain link
- the mood: dark, sunset, ocean or rose
- a password, if it isn't for everyone (hashed with Argon2)
- how long it lasts: 24 hours, 7 days, 30 days or forever

**They see** the note, the song and how many people opened it, counted once per IP address.

**What the server knows.** No accounts and no cookies, but it does store the IP address of everyone who opens a message, for the counter and the limits (60 requests a minute, 5 new messages an hour). Expired messages stop showing and get marked as deleted once a day. The rows stay in the database.

## Fix this before you host it

The migration in `migrations/` runs on every start and is written for an empty database. It begins with `DROP TABLE messages`, then creates tables that already exist on the second start, so restarting on the same database fails. Sort that out before you use it for anything real.

## Try it on your machine

With Rust and PostgreSQL 14 or newer:

```sh
createdb soundofus
cp .env.example .env    # set DATABASE_URL
cargo run               # http://localhost:3000
```

`PORT` and `RUST_LOG` are optional. `cargo test` covers the embed links and password hashing.

A message's life in four routes: `GET /` is the form, `POST /create` saves it, `GET /m/{id}` shows it or asks for the password, and `POST /m/{id}/unlock` checks that password.

Axum, SQLx, Askama and Tokio underneath. MIT licensed.
