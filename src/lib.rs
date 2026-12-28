//! axum + sqlx notes API on vDB MariaDB.

pub mod config;
pub mod db;
pub mod notes;

use axum::routing::{get, patch};
use axum::Router;

pub use notes::AppState;

/// Build the HTTP router.
pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/health", get(notes::health))
        .route("/notes", get(notes::list).post(notes::create))
        .route("/notes/{id}", patch(notes::set_done))
        .with_state(state)
}
