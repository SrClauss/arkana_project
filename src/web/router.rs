use axum::{
    routing::{get, post},
    Router,
};

use crate::web::{
    handlers::{
        index::index,
        story::{choose, delete_story, show_story, start_story, start_story_confirmed},
    },
    state::AppState,
};

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/story/start", post(start_story))
        .route("/story/start-confirmed", post(start_story_confirmed))
        .route("/story/{chain_id}", get(show_story))
        .route("/story/{chain_id}/choose", post(choose))
        .route("/story/{chain_id}/delete", post(delete_story))
        .with_state(state)
}
