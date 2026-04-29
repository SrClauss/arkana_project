pub mod ai;
pub mod context;
pub mod db;
pub mod models;
pub mod repositories;
pub mod services;
pub mod web;

use std::sync::Arc;

use ai::{gemini::GeminiClient, story_service::StoryService};
use context::{embedding::NoopEmbedding, retriever::ContextRetriever};
use repositories::{
    chain_repo::ChainRepo, graph_repo::GraphRepo, place_repo::PlaceRepo,
};
use tera::Tera;
use web::{router::build_router, state::AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    // Nivel de log configuravel via RUST_LOG (ex: RUST_LOG=dnd=debug cargo run)
    // Padrao: info para todas as crates, debug para a crate dnd
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,dnd=debug")),
        )
        .with_target(false)
        .with_file(true)
        .with_line_number(true)
        .init();

    // -----------------------------------------------------------------------
    // Banco
    // -----------------------------------------------------------------------
    let db = db::connect("./narrative.db").await?;
    tracing::info!("Banco SurrealDB inicializado.");

    // -----------------------------------------------------------------------
    // Repositorios
    // -----------------------------------------------------------------------
    let chain_repo = Arc::new(ChainRepo::new(db.clone()));
    let place_repo = Arc::new(PlaceRepo::new(db.clone()));
    let graph_repo = Arc::new(GraphRepo::new(db.clone()));

    // -----------------------------------------------------------------------
    // Context retriever (embedding noop — troque por OpenAiEmbedding)
    // -----------------------------------------------------------------------
    let embedder = Box::new(NoopEmbedding::new(1536));
    let retriever = Arc::new(ContextRetriever::new(db.clone(), embedder));

    // -----------------------------------------------------------------------
    // Gemini
    // -----------------------------------------------------------------------
    let api_key = std::env::var("GEMINI_API_KEY").unwrap_or_else(|_| {
        tracing::warn!("GEMINI_API_KEY nao definida — chamadas ao Gemini falharao.");
        String::new()
    });
    let model = std::env::var("GEMINI_MODEL")
        .unwrap_or_else(|_| "gemini-3.1-flash-preview".to_string());
    tracing::info!(model = %model, "[Gemini] Usando modelo principal");

    let prologue_model = std::env::var("GEMINI_PROLOGUE_MODEL")
        .unwrap_or_else(|_| "gemini-3.1-pro-preview".to_string());
    tracing::info!(prologue_model = %prologue_model, "[Gemini] Usando modelo de prologo");

    let gemini = Arc::new(GeminiClient::new(api_key.clone(), model));
    let prologue_gemini = Arc::new(GeminiClient::new(api_key, prologue_model));

    // -----------------------------------------------------------------------
    // StoryService
    // -----------------------------------------------------------------------
    let story_service = Arc::new(StoryService::new(
        gemini,
        prologue_gemini,
        chain_repo,
        place_repo,
        graph_repo,
        retriever,
    ));

    // -----------------------------------------------------------------------
    // Templates Tera
    // -----------------------------------------------------------------------
    let tera = Tera::new("templates/**/*.html").map_err(|e| {
        anyhow::anyhow!("Erro ao carregar templates Tera: {e}")
    })?;
    let tera = Arc::new(tera);

    // -----------------------------------------------------------------------
    // Router Axum
    // -----------------------------------------------------------------------
    let state = AppState { story_service, tera };
    let router = build_router(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    tracing::info!("Servidor rodando em http://0.0.0.0:3000");
    axum::serve(listener, router).await?;

    Ok(())
}

