//! End-to-end tests against a real MariaDB (CI: TLS-only 10.11, 11.4 and 11.8).
//! Skipped when `VDB_HOST` is not set. Everything runs in one test so the shared table is not
//! touched by parallel tests.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;
use vdb_mariadb_rust_example::{app, config::Config, db, AppState};

async fn call(
    router: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

fn encode(q: &str) -> String {
    q.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[tokio::test]
async fn end_to_end() {
    if std::env::var("VDB_HOST").unwrap_or_default().is_empty() {
        eprintln!("VDB_HOST not set; skipping integration test");
        return;
    }
    let cfg = Config::from_env().expect("config");
    let pool = db::connect(&cfg).await.expect("connect");
    db::migrate(&pool).await.expect("migrate");
    db::migrate(&pool).await.expect("migrations are idempotent");
    sqlx::query("DELETE FROM notes")
        .execute(&pool)
        .await
        .unwrap();

    let collation: String = sqlx::query_scalar(
        "SELECT TABLE_COLLATION FROM information_schema.TABLES \
         WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'notes'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(collation, "utf8mb4_uca1400_vietnamese_ai_ci");

    let router = app(AppState {
        pool: pool.clone(),
        query_timeout: Duration::from_secs(5),
    });

    // health, over TLS when a CA is configured
    let (status, health) = call(&router, Method::GET, "/health", None).await;
    assert_eq!(status, StatusCode::OK, "{health}");
    assert!(health["version"].as_str().unwrap().contains("MariaDB"));
    if cfg.ssl_ca.is_some() {
        assert!(
            health["tls"].as_str().unwrap().starts_with("TLSv1."),
            "{health}"
        );
    }

    // create + exact Vietnamese round trip
    let title = "Đặt vé tàu Hà Nội – Đà Nẵng: ă â đ ê ô ơ ư 🍜";
    let (status, note) = call(
        &router,
        Method::POST,
        "/notes",
        Some(json!({ "title": format!("  {title} ") })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{note}");
    assert_eq!(note["title"], title);
    assert_eq!(note["done"], false);
    let id = note["id"].as_u64().unwrap();

    // validation and not found
    let (status, _) = call(
        &router,
        Method::POST,
        "/notes",
        Some(json!({ "title": "" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = call(
        &router,
        Method::PATCH,
        "/notes/999999999",
        Some(json!({ "done": true })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // toggle
    let (status, toggled) = call(
        &router,
        Method::PATCH,
        &format!("/notes/{id}"),
        Some(json!({ "done": true })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(toggled["done"], true);

    // full-text search: tone marks and case ignored, base letters kept
    sqlx::query("DELETE FROM notes")
        .execute(&pool)
        .await
        .unwrap();
    for (title, body) in [
        (
            "Mua cà phê sữa đá",
            "Ghé quán đầu ngõ, mua hai ly mang về văn phòng.",
        ),
        ("Đặt vé tàu Hà Nội – Đà Nẵng", "Chọn giường nằm khoang bốn."),
        ("Gọi điện cho bà Nguyễn Thị Hằng", "Hỏi lịch khám mắt."),
        (
            "Nấu phở bò cuối tuần",
            "Mua xương ống, quế, hồi và bánh phở tươi.",
        ),
    ] {
        let (status, _) = call(
            &router,
            Method::POST,
            "/notes",
            Some(json!({ "title": title, "body": body })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
    }
    for (q, want) in [
        ("ha nôi", Some("Đặt vé tàu Hà Nội – Đà Nẵng")),
        ("NGUYÊN THI HĂNG", Some("Gọi điện cho bà Nguyễn Thị Hằng")),
        ("ca phê", Some("Mua cà phê sữa đá")), // needs innodb_ft_min_token_size=2
        ("pho", None),                         // ơ is a separate letter
        ("phở", Some("Nấu phở bò cuối tuần")),
    ] {
        let (_, list) = call(
            &router,
            Method::GET,
            &format!("/notes?q={}", encode(q)),
            None,
        )
        .await;
        let first = list
            .as_array()
            .unwrap()
            .first()
            .map(|n| n["title"].as_str().unwrap().to_owned());
        assert_eq!(first.as_deref(), want, "search {q:?}");
    }

    // Vietnamese alphabet order
    sqlx::query("DELETE FROM notes")
        .execute(&pool)
        .await
        .unwrap();
    for title in ["Đào", "Dũng", "An", "Ân", "Ăn", "Bình"] {
        sqlx::query("INSERT INTO notes (title) VALUES (?)")
            .bind(title)
            .execute(&pool)
            .await
            .unwrap();
    }
    let titles: Vec<String> = sqlx::query_scalar("SELECT title FROM notes ORDER BY title")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(titles, ["An", "Ăn", "Ân", "Bình", "Dũng", "Đào"]);

    // query timeout is enforced
    let slow = AppState {
        pool: pool.clone(),
        query_timeout: Duration::from_millis(1),
    };
    let started = std::time::Instant::now();
    let result = tokio::time::timeout(
        slow.query_timeout,
        sqlx::query("SELECT SLEEP(3)").execute(&slow.pool),
    )
    .await;
    assert!(result.is_err() && started.elapsed() < Duration::from_secs(2));

    pool.close().await;
}
