> **English** | [Tiếng Việt](README.vi.md)

# vdb-mariadb-rust-example

[![CI](https://github.com/hitechcloudvn/vdb-mariadb-rust-example/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/vdb-mariadb-rust-example/actions/workflows/ci.yml)

A notes API in Rust on [vDB MariaDB](https://hitechcloud.vn/en/vdb-mariadb/) with
[axum](https://github.com/tokio-rs/axum) and [sqlx](https://github.com/launchbadge/sqlx) (MySQL driver,
rustls):

* **TLS with verification**: `MySqlSslMode::VerifyIdentity` + `ssl_ca`, so only the vDB CA is
  trusted and the host name must match.
* **Migrations** embedded with `sqlx::migrate!` and applied at start-up (sqlx takes a `GET_LOCK`).
* **Timeouts**: per-query `tokio::time::timeout` (`504` on expiry), pool acquire timeout, max
  connection lifetime so a failover is picked up.
* **Graceful shutdown** on SIGINT/SIGTERM, then `pool.close()`.
* `GET /health` with version, TLS protocol and pool size; Vietnamese full-text search; JSON errors
  that never include driver details.

> Independent project by HiTechCloud. Not an official product of, and not endorsed by, the MariaDB
> Foundation or MariaDB plc. MariaDB is a trademark of MariaDB plc / MariaDB Foundation.

CI runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and unit tests, then the
integration test and a start/probe/SIGTERM check of the release binary against **TLS-only MariaDB
10.11, 11.4 and 11.8** (the LTS versions vDB MariaDB offers).

## Quick start

Requires a stable Rust toolchain, Docker and OpenSSL for the local database.

```bash
scripts/gen-certs.sh certs                    # throwaway CA, valid 2 days
export VDB_PASSWORD=<local-password> DB_ROOT_PASSWORD=<local-root-password>
scripts/start-mariadb.sh 11.4                 # or 10.11 / 11.8
export VDB_HOST=127.0.0.1 VDB_USER=app VDB_DATABASE=notes VDB_SSL_CA=$PWD/certs/ca.pem
cargo run                                     # :8080, applies migrations
curl -s localhost:8080/health
curl -s -XPOST localhost:8080/notes -H 'content-type: application/json' \
     -d '{"title":"Nấu phở bò","body":"Mua bánh phở"}'
cargo test                                    # the integration test runs when VDB_HOST is set
```

## Connect to vDB MariaDB

Set the values from the [customer portal](https://my.hitechcloud.vn) (see [`.env.example`](.env.example)):

```bash
export VDB_HOST=<your-vdb-host> VDB_PORT=3306 VDB_USER=<user> VDB_PASSWORD=<password> \
       VDB_DATABASE=notes VDB_SSL_CA=/path/to/vdb-ca.pem
```

Optional: `ADDR` (`0.0.0.0:8080`), `VDB_POOL_SIZE` (10), `VDB_CONNECT_TIMEOUT_MS` (5000),
`VDB_QUERY_TIMEOUT_MS` (10000), `RUST_LOG`.

## API

| Route | |
|---|---|
| `GET /health` | `{"status":"ok","version","tls","pool"}` or `503 {"status":"error"}` |
| `GET /notes?q=` | list or full-text search |
| `POST /notes` | `{"title","body"}` → `201`; `422` on invalid input |
| `PATCH /notes/{id}` | `{"done": true}` |

## Vietnamese search: what the collation does

`utf8mb4_uca1400_vietnamese_ai_ci` ignores tone marks and case but keeps `ă â đ ê ô ơ ư` as separate
letters: `ha nôi` finds `Hà Nội`, `NGUYÊN THI HĂNG` finds `Nguyễn Thị Hằng`, `pho` does **not** find
`phở`. For fully mark-free search use `utf8mb4_uca1400_ai_ci` on that column. Two-letter syllables
need `innodb_ft_min_token_size=2` (on vDB MariaDB, ask support to set it). The integration test pins
these rules down.

## Related

* [vdb-mariadb-snippets](https://github.com/hitechcloudvn/vdb-mariadb-snippets): connection code in eight languages
* [vdb-mariadb-go-example](https://github.com/hitechcloudvn/vdb-mariadb-go-example): the same API in Go
* Official MariaDB AI tooling (MCP and agent plugins): [mariadb/ai-plugins](https://github.com/mariadb/ai-plugins)

## License

[Apache-2.0](LICENSE) © 2026 HiTechCloud
