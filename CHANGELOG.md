# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- axum + sqlx notes API on vDB MariaDB: VerifyIdentity TLS, embedded migrations, per-query
  timeouts, graceful shutdown, `/health`, Vietnamese full-text search.
- fmt, clippy -D warnings, unit tests; integration test against TLS-only MariaDB 10.11, 11.4
  and 11.8 in CI.
