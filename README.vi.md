<p align="center"><img src="docs/presentation/images/banner-vi.png" alt="API ghi chú viết bằng Rust trên vDB MariaDB: axum và sqlx với TLS có kiểm tra, timeout từng truy vấn, migration nhúng và tắt êm"></p>

# API ghi chú viết bằng Rust trên vDB MariaDB

[English](README.md) · **Tiếng Việt**

Một dịch vụ HTTP nhỏ cho lập trình viên Rust kết nối tới HiTechCloud vDB MariaDB bằng [axum](https://github.com/tokio-rs/axum) và [sqlx](https://github.com/launchbadge/sqlx) (driver MySQL, rustls). API giống hệt ví dụ viết bằng Go nên bạn có thể so hai bản. Ví dụ cho thấy cách bắt buộc xác minh máy chủ, giới hạn thời gian truy vấn và đóng pool đúng cách. Cần Rust bản stable, và Docker cho database cục bộ.

> Dự án độc lập của HiTechCloud. Không phải sản phẩm chính thức của, và không được MariaDB Foundation hay MariaDB plc bảo trợ. MariaDB là nhãn hiệu của MariaDB plc / MariaDB Foundation.

**Showcase**: [tính năng, luồng xử lý, thành phần](docs/presentation/SHOWCASE.vi.md) · **Bài giới thiệu**: [PowerPoint](docs/presentation/vdb-mariadb-rust-example-vi.pptx), [PDF](docs/presentation/vdb-mariadb-rust-example-vi.pdf)

<p align="center"><img src="docs/presentation/images/features-vi.png" alt="Ví dụ minh hoạ điều gì: TLS có kiểm tra; Timeout truy vấn; Migration nhúng; Tắt êm; Tìm kiếm tiếng Việt; Lỗi kín đáo"></p>

## Cách hoạt động

<p align="center"><img src="docs/presentation/images/flow-vi.png" alt="Đọc cấu hình → Kết nối, migration → Xử lý request → Truy vấn có hạn → Dừng"></p>

## Chi tiết phần database

* **TLS có kiểm tra**: `MySqlSslMode::VerifyIdentity` + `ssl_ca`, chỉ tin CA của vDB và tên máy chủ phải khớp.
* **Migration** nhúng bằng `sqlx::migrate!`, chạy khi khởi động (sqlx giữ `GET_LOCK`).
* **Timeout**: `tokio::time::timeout` cho từng truy vấn (`504` khi hết giờ), timeout lấy kết nối từ pool,
  thời gian sống tối đa của kết nối để nhận failover.
* **Tắt êm** khi nhận SIGINT/SIGTERM, sau đó `pool.close()`.
* `GET /health` trả phiên bản, giao thức TLS và kích thước pool; tìm kiếm toàn văn tiếng Việt; lỗi JSON
  không bao giờ chứa chi tiết của driver.

## Chạy nhanh

Cần Rust stable, Docker và OpenSSL cho cơ sở dữ liệu cục bộ.

```bash
scripts/gen-certs.sh certs                    # CA dùng một lần, hiệu lực 2 ngày
export VDB_PASSWORD=<local-password> DB_ROOT_PASSWORD=<local-root-password>
scripts/start-mariadb.sh 11.4                 # hoặc 10.11 / 11.8
export VDB_HOST=127.0.0.1 VDB_USER=app VDB_DATABASE=notes VDB_SSL_CA=$PWD/certs/ca.pem
cargo run                                     # :8080, tự chạy migration
curl -s localhost:8080/health
curl -s -XPOST localhost:8080/notes -H 'content-type: application/json' \
     -d '{"title":"Nấu phở bò","body":"Mua bánh phở"}'
cargo test                                    # integration test chạy khi có VDB_HOST
```

## Kết nối tới vDB MariaDB

Đặt các giá trị lấy từ [cổng khách hàng](https://my.hitechcloud.vn) (xem [`.env.example`](.env.example)):

```bash
export VDB_HOST=<your-vdb-host> VDB_PORT=3306 VDB_USER=<user> VDB_PASSWORD=<password> \
       VDB_DATABASE=notes VDB_SSL_CA=/path/to/vdb-ca.pem
```

Tuỳ chọn: `ADDR` (`0.0.0.0:8080`), `VDB_POOL_SIZE` (10), `VDB_CONNECT_TIMEOUT_MS` (5000),
`VDB_QUERY_TIMEOUT_MS` (10000), `RUST_LOG`.

## API

| Route | |
|---|---|
| `GET /health` | `{"status":"ok","version","tls","pool"}` hoặc `503 {"status":"error"}` |
| `GET /notes?q=` | liệt kê hoặc tìm kiếm toàn văn |
| `POST /notes` | `{"title","body"}` → `201`; `422` khi dữ liệu không hợp lệ |
| `PATCH /notes/{id}` | `{"done": true}` |

## Tìm kiếm tiếng Việt: collation làm gì

`utf8mb4_uca1400_vietnamese_ai_ci` bỏ qua dấu thanh và hoa thường nhưng coi `ă â đ ê ô ơ ư` là chữ cái
riêng: `ha nôi` tìm ra `Hà Nội`, `NGUYÊN THI HĂNG` tìm ra `Nguyễn Thị Hằng`, `pho` **không** tìm ra `phở`.
Muốn tìm hoàn toàn không dấu, dùng `utf8mb4_uca1400_ai_ci` cho cột đó. Âm tiết hai chữ cần
`innodb_ft_min_token_size=2` (trên vDB MariaDB, liên hệ bộ phận hỗ trợ để đặt). Integration test khẳng
định đúng các quy tắc này.

## Liên quan

* [vdb-mariadb-snippets](https://github.com/hitechcloudvn/vdb-mariadb-snippets): mã kết nối bằng tám ngôn ngữ
* [vdb-mariadb-go-example](https://github.com/hitechcloudvn/vdb-mariadb-go-example): cùng API viết bằng Go
* Công cụ AI chính thức của MariaDB (MCP và plugin cho agent): [mariadb/ai-plugins](https://github.com/mariadb/ai-plugins)

## CI

[![CI](https://github.com/hitechcloudvn/vdb-mariadb-rust-example/actions/workflows/ci.yml/badge.svg)](https://github.com/hitechcloudvn/vdb-mariadb-rust-example/actions/workflows/ci.yml)

CI chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và unit test, sau đó integration
test và kiểm tra khởi động/thăm dò/SIGTERM của bản release trên **MariaDB 10.11, 11.4 và 11.8 chỉ nhận
TLS** (các bản LTS vDB MariaDB cung cấp).

## Giấy phép

[Apache-2.0](LICENSE) © 2026 HiTechCloud

## Tài liệu dự án

[Giấy phép](LICENSE) · [Chính sách bảo mật](SECURITY.md) · [Đóng góp](CONTRIBUTING.md) · [Quy tắc ứng xử](CODE_OF_CONDUCT.md) · [Hỗ trợ](SUPPORT.md) · [Nhật ký thay đổi](CHANGELOG.md)
