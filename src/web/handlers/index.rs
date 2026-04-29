use axum::{
    extract::State,
    response::Html,
};
use tera::Context;

use crate::web::state::AppState;

/// GET / — exibe o formulario de premissa e lista historias existentes.
pub async fn index(State(state): State<AppState>) -> Html<String> {
    let mut ctx = Context::new();

    let stories = state.story_service.list_stories().await.unwrap_or_default();
    let has_stories = !stories.is_empty();
    ctx.insert("stories", &stories);
    ctx.insert("has_stories", &has_stories);

    match state.tera.render("index.html", &ctx) {
        Ok(html) => Html(html),
        Err(e) => Html(format!(
            "<h1>Erro ao renderizar template</h1><pre>{e}</pre>"
        )),
    }
}
