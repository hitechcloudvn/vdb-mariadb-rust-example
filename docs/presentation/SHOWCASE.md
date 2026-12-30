<p align="center"><img src="images/banner-en.png" alt="Rust notes API on vDB MariaDB"></p>

# Rust notes API on vDB MariaDB: showcase

**English** · [Tiếng Việt](SHOWCASE.vi.md) · [Back to README](../../README.md)

axum and sqlx with verified TLS, per-query timeouts, embedded migrations and clean shutdown.

Download: [PowerPoint](vdb-mariadb-rust-example-en.pptx) · [PDF](vdb-mariadb-rust-example-en.pdf)

## The parts people forget in a first service

| Before | With this project |
| --- | --- |
| TLS is on, but any server name is accepted | VerifyIdentity with ssl_ca: only the vDB CA and the right host name |
| A stuck query keeps the client waiting | tokio::time::timeout ends it and the API answers 504 |
| Internal database errors appear in responses | JSON errors never contain driver details |

## What the example shows

<img src="images/features-en.png" alt="Verified TLS; Query timeout; Embedded migrations; Graceful shutdown; Vietnamese search; Quiet errors">

## Life of a request

<img src="images/flow-en.png" alt="Load settings → Connect and migrate → Handle request → Query with a limit → Stop">

## Five source files

| Part | What it does |
| --- | --- |
| src/main.rs | Start-up, signals and shutdown |
| src/config.rs | Environment parsing, all errors at once |
| src/db.rs | Connect options, pool and migrations |
| src/notes.rs | Handlers, validation, search and error type |
| src/lib.rs | Router, shared with the integration test |
| tests/integration.rs | API test against a TLS-only MariaDB |

## Run and test

1. Create certificates and start MariaDB with the two scripts
2. Export the VDB_* variables and run cargo run
3. Call /health and /notes, then run cargo test

```bash
scripts/gen-certs.sh certs
export VDB_PASSWORD=<local> DB_ROOT_PASSWORD=<local-root>
scripts/start-mariadb.sh 11.4
export VDB_HOST=127.0.0.1 VDB_USER=app VDB_DATABASE=notes
export VDB_SSL_CA=$PWD/certs/ca.pem

cargo run
curl -s localhost:8080/health
curl -s 'localhost:8080/notes?q=phở'
cargo test
```

## Know these limits

- **No read-replica routing.** All queries use one host. The FastAPI and Next.js examples show the split
- **No authentication.** The default address is 0.0.0.0:8080. Set ADDR or add login before you expose it
- **Short syllables.** Two-letter words need innodb_ft_min_token_size=2. On vDB, ask support to set it

## Deck preview

[<img src="images/deck-en.png" alt="Deck preview">](vdb-mariadb-rust-example-en.pdf)
