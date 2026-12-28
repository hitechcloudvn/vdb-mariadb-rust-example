//! Notes API handlers.

use std::future::Future;
use std::time::Duration;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::MySqlPool;

#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub query_timeout: Duration,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub body: Option<String>,
    pub done: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug)]
pub enum AppError {
    Validation(String),
    NotFound,
    Timeout,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        match error {
            sqlx::Error::RowNotFound => Self::NotFound,
            other => Self::Database(other),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Validation(message) => (StatusCode::UNPROCESSABLE_ENTITY, message),
            Self::NotFound => (StatusCode::NOT_FOUND, "note not found".to_owned()),
            Self::Timeout => (StatusCode::GATEWAY_TIMEOUT, "database timeout".to_owned()),
            Self::Database(error) => {
                // Log the details; never send driver errors (user, host) to the client.
                tracing::error!(%error, "database error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal error".to_owned(),
                )
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

/// Run a query with the per-request timeout.
async fn timed<T>(
    limit: Duration,
    query: impl Future<Output = Result<T, sqlx::Error>>,
) -> Result<T, AppError> {
    tokio::time::timeout(limit, query)
        .await
        .map_err(|_| AppError::Timeout)?
        .map_err(AppError::from)
}

/// Keep letters, digits and single spaces so input cannot use full-text operators.
pub fn search_terms(q: &str) -> String {
    let cleaned: String = q
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(200)
        .collect()
}

#[derive(Debug, Deserialize)]
pub struct NewNote {
    pub title: String,
    pub body: Option<String>,
}

/// Trim and check a new note; lengths are counted in characters, not bytes.
pub fn validate(input: NewNote) -> Result<(String, Option<String>), AppError> {
    let title = input.title.trim().to_owned();
    if title.is_empty() {
        return Err(AppError::Validation("title is required".into()));
    }
    if title.chars().count() > 200 {
        return Err(AppError::Validation(
            "title is longer than 200 characters".into(),
        ));
    }
    let body = input
        .body
        .map(|b| b.trim().to_owned())
        .filter(|b| !b.is_empty());
    if body.as_ref().is_some_and(|b| b.chars().count() > 10_000) {
        return Err(AppError::Validation("body is too long".into()));
    }
    Ok((title, body))
}

const COLUMNS: &str = "id, title, body, done, created_at";

async fn fetch(state: &AppState, id: u64) -> Result<Note, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM notes WHERE id = ?");
    timed(
        state.query_timeout,
        sqlx::query_as::<_, Note>(&sql)
            .bind(id)
            .fetch_one(&state.pool),
    )
    .await
}

pub async fn health(State(state): State<AppState>) -> Response {
    let query = sqlx::query_as::<_, (String, Option<String>)>(
        "SELECT VERSION(), (SELECT VARIABLE_VALUE FROM information_schema.SESSION_STATUS \
         WHERE VARIABLE_NAME = 'Ssl_version')",
    )
    .fetch_one(&state.pool);
    match timed(Duration::from_secs(2), query).await {
        Ok((version, tls)) => Json(json!({
            "status": "ok",
            "version": version,
            "tls": tls.filter(|t| !t.is_empty()).unwrap_or_else(|| "none".into()),
            "pool": { "size": state.pool.size(), "idle": state.pool.num_idle() },
        }))
        .into_response(),
        Err(error) => {
            tracing::warn!(?error, "health check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "status": "error" })),
            )
                .into_response()
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListParams {
    #[serde(default)]
    pub q: String,
}

/// List notes, or full-text matches. The column collation `utf8mb4_uca1400_vietnamese_ai_ci`
/// ignores tone marks and case ("ha nôi" finds "Hà Nội") but keeps ă â đ ê ô ơ ư as separate
/// letters ("pho" does not find "phở").
pub async fn list(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> Result<Json<Vec<Note>>, AppError> {
    let terms = search_terms(&params.q);
    let notes = if terms.is_empty() {
        let sql = format!("SELECT {COLUMNS} FROM notes ORDER BY done, id DESC LIMIT 50");
        timed(
            state.query_timeout,
            sqlx::query_as::<_, Note>(&sql).fetch_all(&state.pool),
        )
        .await?
    } else {
        let sql = format!(
            "SELECT {COLUMNS} FROM notes \
             WHERE MATCH (title, body) AGAINST (? IN NATURAL LANGUAGE MODE) \
             ORDER BY MATCH (title, body) AGAINST (? IN NATURAL LANGUAGE MODE) DESC, id DESC \
             LIMIT 50"
        );
        timed(
            state.query_timeout,
            sqlx::query_as::<_, Note>(&sql)
                .bind(&terms)
                .bind(&terms)
                .fetch_all(&state.pool),
        )
        .await?
    };
    Ok(Json(notes))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<NewNote>,
) -> Result<(StatusCode, Json<Note>), AppError> {
    let (title, body) = validate(input)?;
    let result = timed(
        state.query_timeout,
        sqlx::query("INSERT INTO notes (title, body) VALUES (?, ?)")
            .bind(title)
            .bind(body)
            .execute(&state.pool),
    )
    .await?;
    let note = fetch(&state, result.last_insert_id()).await?;
    Ok((StatusCode::CREATED, Json(note)))
}

#[derive(Debug, Deserialize)]
pub struct Patch {
    pub done: bool,
}

pub async fn set_done(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(patch): Json<Patch>,
) -> Result<Json<Note>, AppError> {
    timed(
        state.query_timeout,
        sqlx::query("UPDATE notes SET done = ? WHERE id = ?")
            .bind(patch.done)
            .bind(id)
            .execute(&state.pool),
    )
    .await?;
    // rows_affected is 0 for both a missing and an unchanged row; fetch tells them apart.
    Ok(Json(fetch(&state, id).await?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_terms_strip_operators() {
        assert_eq!(search_terms("  Hà   Nội 2026 "), "Hà Nội 2026");
        assert_eq!(
            search_terms(r#"+phở -bò "cà phê"* (x) ~y @3 <z>"#),
            "phở bò cà phê x y 3 z"
        );
        assert_eq!(search_terms("'; DROP TABLE notes; --"), "DROP TABLE notes");
        assert_eq!(search_terms("+++***"), "");
        assert_eq!(search_terms(&"ă".repeat(250)).chars().count(), 200);
    }

    #[test]
    fn validate_trims_and_counts_characters() {
        let (title, body) = validate(NewNote {
            title: "  Nấu phở bò ".into(),
            body: Some("   ".into()),
        })
        .unwrap();
        assert_eq!(title, "Nấu phở bò");
        assert_eq!(body, None);
        assert!(validate(NewNote {
            title: "ă".repeat(200),
            body: None
        })
        .is_ok());
        for bad in [String::new(), "   ".into(), "ă".repeat(201)] {
            assert!(matches!(
                validate(NewNote {
                    title: bad,
                    body: None
                }),
                Err(AppError::Validation(_))
            ));
        }
    }
}
