use serde::{Deserialize, Serialize};
use surrealdb::sql::Thing;

/// Uma opcao narrativa apresentada ao final de uma Chain.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Choice {
    #[serde(default)]
    pub id: Option<Thing>,
    pub text: String,
    /// Pre-condicoes narrativas (ex: chave = "aliado_vivo", valor = "true").
    /// Sao condicoes de historia, nao de estado de jogador.
    #[serde(default)]
    pub requirements: Vec<Requirement>,
    /// Chain para a qual esta escolha leva. Option para nao quebrar na leitura inline.
    #[serde(default)]
    pub target_chain: Option<Thing>,
}

/// Condicao narrativa simples: chave/valor de estado de historia.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Requirement {
    pub key: String,
    pub expected_value: String,
}
