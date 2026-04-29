use serde::{Deserialize, Serialize};
use surrealdb::sql::Thing;

use crate::ai::author_style::AuthorStyle;
use crate::models::narrative::{
	choice::Choice,
	consequence::Consequence,
	event::Event,
};

/// No central do grafo narrativo.
/// Cada Chain representa um beat/cena da historia com seu evento,
/// consequencias e a escolha que leva ao proximo no.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chain {
    #[serde(default)]
    pub id: Option<Thing>,
    pub title: String,
    pub event: Event,
    /// Escolha apresentada ao final desta cena (None = fim de arco).
    #[serde(default)]
    pub choice: Option<Choice>,
    pub consequence: Consequence,
    /// Chain pai — None indica raiz de um arco narrativo.
    #[serde(default)]
    pub parent_chain: Option<Thing>,
    #[serde(default = "default_chain_status")]
    pub status: ChainStatus,
    /// Resumo de 1-2 frases desta cena para contexto de IA.
    #[serde(default)]
    pub summary: Option<String>,
    /// Tags narrativas para filtros rapidos de retrieval.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Vetor semantico gerado por EmbeddingProvider.
    #[serde(default)]
    pub embedding: Option<Vec<f32>>,
    /// Choices geradas pelo Gemini para esta cena (persistidas para re-exibicao).
    #[serde(default)]
    pub scene_choices: Vec<String>,
    /// Quando a IA decide autonomamente, contem o indice (0/1/2) da choice imposta
    /// pelo destino. None = jogador escolhe livremente.
    #[serde(default)]
    pub auto_choice: Option<u8>,
    /// Prologo expandido gerado na cena de abertura (apenas chains raiz).
    #[serde(default)]
    pub prologue: Option<String>,    /// Estilo narrativo do autor escolhido pelo jogador.
    #[serde(default)]
    pub author_style: AuthorStyle,}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ChainStatus {
    Draft,
    Active,
    Resolved,
}

fn default_chain_status() -> ChainStatus {
    ChainStatus::Draft
}
