use axum::{
    extract::{Path, State},
    response::{Html, IntoResponse, Redirect, Response},
    Form,
};
use serde::Deserialize;
use serde_json;
use tera::Context;

use crate::ai::author_style::AuthorStyle;
use crate::web::state::AppState;

// ---------------------------------------------------------------------------
// Formularios
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct PremiseForm {
    pub premise: String,
}

#[derive(Deserialize)]
pub struct StartConfirmedForm {
    pub premise: String,
    pub perspective: String,
    pub author_style: String,
}

#[derive(Deserialize)]
pub struct ChoiceForm {
    pub choice_index: Option<usize>,
    #[serde(default)]
    pub custom_action: String,
}

// ---------------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------------

/// POST /story/start — recebe a premissa e exibe a página de perspectiva.
pub async fn start_story(
    State(state): State<AppState>,
    Form(form): Form<PremiseForm>,
) -> Response {
    let premise = form.premise.trim().to_string();
    if premise.is_empty() {
        return render_error(&state, "A premissa não pode ser vazia.", Some("/")).into_response();
    }
    let mut ctx = Context::new();
    ctx.insert("premise", &premise);
    match state.tera.render("perspective.html", &ctx) {
        Ok(html) => Html(html).into_response(),
        Err(e) => render_error(&state, &format!("Erro de template: {e}"), Some("/")).into_response(),
    }
}

/// POST /story/start-confirmed — recebe premissa + perspectiva e inicia a história.
pub async fn start_story_confirmed(
    State(state): State<AppState>,
    Form(form): Form<StartConfirmedForm>,
) -> Result<Redirect, Html<String>> {
    let premise = form.premise.trim().to_string();
    let perspective = form.perspective.trim().to_string();
    let perspective = if perspective.is_empty() { "narrador onisciente".to_string() } else { perspective };
    let author_style = serde_json::from_str::<AuthorStyle>(&format!("\"{}\"", form.author_style))
        .unwrap_or_default();

    match state.story_service.start_story(&premise, &perspective, author_style).await {
        Ok(scene) => Ok(Redirect::to(&format!("/story/{}", scene.chain_id))),
        Err(e) => Err(render_error(
            &state,
            &format!("Erro ao iniciar história: {e}"),
            Some("/"),
        )),
    }
}

/// GET /story/{chain_id} — exibe o capítulo. Sem auto-redirect; navegação é feita via prev/next.
pub async fn show_story(
    State(state): State<AppState>,
    Path(chain_id): Path<String>,
) -> Response {
    let result = load_scene(&state, &chain_id).await;
    match result {
        Ok(html) => Html(html).into_response(),
        Err(e) => render_error(
            &state,
            &format!("Erro ao carregar cena: {e}"),
            Some("/"),
        )
        .into_response(),
    }
}

/// POST /story/{chain_id}/choose — processa a escolha e avanca a historia.
pub async fn choose(
    State(state): State<AppState>,
    Path(chain_id): Path<String>,
    Form(form): Form<ChoiceForm>,
) -> Result<Redirect, Html<String>> {
    use crate::ai::story_service::parse_thing;
    use crate::repositories::traits::Repository;

    // Busca choices do banco em vez de confiar no round-trip via form hidden
    let thing = parse_thing(&chain_id).map_err(|e| {
        render_error(&state, &format!("Chain inválida: {e}"), Some("/"))
    })?;
    let chain = state
        .story_service
        .chain_repo_ref()
        .get(&thing)
        .await
        .map_err(|e| render_error(&state, &format!("Erro ao buscar cena: {e}"), Some("/")))?;
    let chain = chain.ok_or_else(|| render_error(&state, "Cena não encontrada", Some("/")))?;

    // Resolve o texto da escolha: custom_action tem prioridade sobre choice_index
    let choice_text: String;
    if !form.custom_action.trim().is_empty() {
        choice_text = form.custom_action.trim().to_string();
        // Persiste a ação livre nas choices para fins de histórico
        tracing::info!(chain_id, custom = %choice_text, "[choose] ação livre do jogador");
    } else {
        let idx = form.choice_index.ok_or_else(|| {
            render_error(&state, "Nenhuma escolha foi selecionada.", Some(&format!("/story/{chain_id}")))
        })?;
        let choices = if chain.scene_choices.is_empty() {
            tracing::warn!(chain_id, "[choose] scene_choices vazio no banco — regenerando");
            state
                .story_service
                .regenerate_choices(&chain_id, &chain.event.description)
                .await
                .map_err(|e| render_error(&state, &format!("Falha ao regenerar choices: {e}"), Some(&format!("/story/{chain_id}"))))?
        } else {
            chain.scene_choices
        };
        tracing::debug!(chain_id, choices_count = choices.len(), choice_index = idx, "[choose] executando escolha");
        choice_text = choices
            .get(idx)
            .ok_or_else(|| render_error(&state, &format!("Índice de choice inválido: {idx}"), Some(&format!("/story/{chain_id}"))))?  
            .clone();
    }

    match state
        .story_service
        .continue_story_with_text(&chain_id, &choice_text, chain.author_style)
        .await
    {
        Ok(scene) => Ok(Redirect::to(&format!("/story/{}", scene.chain_id))),
        Err(e) => Err(render_error(
            &state,
            &format!("Erro ao continuar historia: {e}"),
            Some(&format!("/story/{chain_id}")),
        )),
    }
}

// ---------------------------------------------------------------------------
// Helpers privados
// ---------------------------------------------------------------------------

/// Carrega a cena atual do banco e renderiza o template story.html.
/// Nota: as choices sao re-geradas pelo Gemini na proxima chamada —
/// aqui precisamos regenera-las ou armazena-las. Para simplicidade,
/// armazenamos as choices na chain (campo `choice`) ou chamamos
/// get_history para reconstruir o contexto.
///
/// Estrategia: buscamos a chain, se ela for Active usamos choices
/// armazenadas em `chain.event.tags` como fallback. O fluxo correto
/// e: start_story / continue_story retornam o scene com choices;
/// o redirect leva para show_story que precisa exibir as choices.
/// Solucao: armazenamos as choices em um campo extra via session URL.
/// Por ora, re-chamamos o Gemini NÃO — guardamos choices como JSON
/// na tabela `story_scene` (cache simples).
async fn load_scene(state: &AppState, chain_id: &str) -> anyhow::Result<String> {
    use crate::ai::story_service::{parse_thing, thing_to_string};
    use crate::models::narrative::chain::Chain as ChainModel;
    use crate::repositories::traits::Repository;

    let thing = parse_thing(chain_id)?;

    let chain = state
        .story_service
        .chain_repo_ref()
        .get(&thing)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Cena nao encontrada: {chain_id}"))?;

    // Capítulo anterior = parent_chain
    let prev_chain_id: Option<String> = chain
        .parent_chain
        .as_ref()
        .map(|t| thing_to_string(t));

    // Próximo capítulo = filho direto desta chain
    let next_chain_id: Option<String> = state
        .story_service
        .chain_repo_ref()
        .db_ref()
        .query("SELECT * FROM chain WHERE parent_chain = $parent LIMIT 1")
        .bind(("parent", thing.clone()))
        .await
        .ok()
        .and_then(|mut r| {
            r.take::<Vec<ChainModel>>(0).ok().and_then(|rows| {
                rows.into_iter().next().and_then(|c| {
                    c.id.map(|t| thing_to_string(&t))
                })
            })
        });

    // is_past = tem próximo capítulo (este já foi superado)
    let is_past = next_chain_id.is_some();

    let history = state.story_service.get_history(chain_id).await?;

    // Regenera choices só se for o capítulo atual (não tem filho ainda)
    let choices = if chain.scene_choices.is_empty() && !is_past {
        tracing::warn!(chain_id, "[Handler] scene_choices vazio — regenerando via Gemini");
        state
            .story_service
            .regenerate_choices(chain_id, &chain.event.description)
            .await
            .unwrap_or_default()
    } else {
        chain.scene_choices.clone()
    };
    let auto_choice = chain.auto_choice;
    let auto_choice_text = auto_choice.and_then(|i| choices.get(i as usize)).cloned();

    let mut ctx = Context::new();
    ctx.insert("chain_id", chain_id);
    ctx.insert("title", &chain.title);
    ctx.insert("scene_text", &chain.event.description);
    ctx.insert("choices", &choices);
    ctx.insert("history", &history);
    ctx.insert("summary", &chain.summary.as_deref().unwrap_or(""));
    ctx.insert("tags", &chain.tags);
    ctx.insert("has_choices", &(!choices.is_empty() && !is_past));
    ctx.insert("is_past", &is_past);
    ctx.insert("prev_chain_id", &prev_chain_id);
    ctx.insert("next_chain_id", &next_chain_id);
    ctx.insert("auto_choice", &auto_choice);
    ctx.insert("has_auto_choice", &(auto_choice.is_some() && !is_past));
    ctx.insert("auto_choice_text", &auto_choice_text);
    ctx.insert("prologue", &chain.prologue);
    ctx.insert("has_prologue", &chain.prologue.is_some());

    state
        .tera
        .render("story.html", &ctx)
        .map_err(|e| anyhow::anyhow!("Erro no template: {e}"))
}

/// Renderiza a pagina de erro.
pub fn render_error(state: &AppState, message: &str, back_url: Option<&str>) -> Html<String> {
    let mut ctx = Context::new();
    ctx.insert("error_message", message);
    ctx.insert("back_url", &back_url.unwrap_or("/"));

    match state.tera.render("error.html", &ctx) {
        Ok(html) => Html(html),
        Err(_) => Html(format!(
            r#"<html><body><h1>Erro</h1><p>{message}</p><a href="{}">Voltar</a></body></html>"#,
            back_url.unwrap_or("/")
        )),
    }
}

// ---------------------------------------------------------------------------
// DELETE story
// ---------------------------------------------------------------------------

/// POST /story/{chain_id}/delete — apaga a historia e redireciona para /.
pub async fn delete_story(
    State(state): State<AppState>,
    Path(chain_id): Path<String>,
) -> Redirect {
    if let Err(e) = state.story_service.delete_story(&chain_id).await {
        tracing::error!(chain_id, error = %e, "Falha ao apagar historia");
    }
    Redirect::to("/")
}
