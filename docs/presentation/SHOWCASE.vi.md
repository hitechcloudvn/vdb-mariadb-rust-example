<p align="center"><img src="images/banner-vi.png" alt="API ghi chú viết bằng Rust trên vDB MariaDB"></p>

# Showcase: API ghi chú viết bằng Rust trên vDB MariaDB

[English](SHOWCASE.md) · **Tiếng Việt** · [Về README](../../README.vi.md)

axum và sqlx với TLS có kiểm tra, timeout từng truy vấn, migration nhúng và tắt êm.

Tải về: [PowerPoint](vdb-mariadb-rust-example-vi.pptx) · [PDF](vdb-mariadb-rust-example-vi.pdf)

## Những thứ hay quên trong dịch vụ đầu tiên

| Trước đây | Với dự án này |
| --- | --- |
| Có TLS nhưng tên máy chủ nào cũng chấp nhận | VerifyIdentity với ssl_ca: chỉ CA của vDB và đúng tên máy chủ |
| Truy vấn bị treo làm khách phải chờ mãi | tokio::time::timeout dừng truy vấn và API trả 504 |
| Lỗi nội bộ của database lộ trong phản hồi | Lỗi JSON không bao giờ chứa chi tiết của driver |

## Ví dụ minh hoạ điều gì

<img src="images/features-vi.png" alt="TLS có kiểm tra; Timeout truy vấn; Migration nhúng; Tắt êm; Tìm kiếm tiếng Việt; Lỗi kín đáo">

## Vòng đời của một request

<img src="images/flow-vi.png" alt="Đọc cấu hình → Kết nối, migration → Xử lý request → Truy vấn có hạn → Dừng">

## Năm tệp mã nguồn

| Thành phần | Nhiệm vụ |
| --- | --- |
| src/main.rs | Khởi động, nhận tín hiệu và tắt |
| src/config.rs | Đọc biến môi trường, báo mọi lỗi một lần |
| src/db.rs | Tuỳ chọn kết nối, pool và migration |
| src/notes.rs | Handler, kiểm dữ liệu, tìm kiếm và kiểu lỗi |
| src/lib.rs | Router, dùng chung với integration test |
| tests/integration.rs | Test API với MariaDB chỉ nhận TLS |

## Chạy và kiểm thử

1. Tạo chứng chỉ và bật MariaDB bằng hai script
2. Đặt các biến VDB_* rồi chạy cargo run
3. Gọi /health và /notes, sau đó chạy cargo test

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

## Các giới hạn cần biết

- **Không định tuyến replica.** Mọi truy vấn dùng một máy chủ. Ví dụ FastAPI và Next.js có phần tách đọc/ghi
- **Chưa có đăng nhập.** Địa chỉ mặc định là 0.0.0.0:8080. Đặt ADDR hoặc thêm xác thực trước khi mở ra ngoài
- **Âm tiết ngắn.** Từ hai chữ cái cần innodb_ft_min_token_size=2. Trên vDB hãy nhờ hỗ trợ đặt giúp

## Xem trước bài giới thiệu

[<img src="images/deck-vi.png" alt="Xem trước bài giới thiệu">](vdb-mariadb-rust-example-vi.pdf)
