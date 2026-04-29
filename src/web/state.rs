use std::sync::Arc;
use tera::Tera;

use crate::ai::story_service::StoryService;

/// Estado compartilhado entre todos os handlers Axum.
/// Clonado por requisicao (Arc e barato de clonar).
#[derive(Clone)]
pub struct AppState {
    pub story_service: Arc<StoryService>,
    pub tera: Arc<Tera>,
}
