use serde::{Deserialize, Serialize};
use surrealdb::sql::Thing;

/// Um acontecimento narrativo em um lugar e momento especifico.
/// `sub_chain` aponta para uma Chain filha no grafo (em vez de embuti-la),
/// permitindo travessias e queries nativas no SurrealDB.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    #[serde(default)]
    pub id: Option<Thing>,
    pub description: String,
    /// Referencia a Place no grafo. Option para nao quebrar ao deserializar
    /// quando embutido como objeto inline em Chain (SurrealDB pode omitir a ref).
    #[serde(default)]
    pub place: Option<Thing>,
    /// Unidades de tempo narrativo relativas ao evento pai.
    #[serde(default)]
    pub time_offset: u32,
    /// Chain filha (sub-historia), referenciada por ID — nao embutida.
    #[serde(default)]
    pub sub_chain: Option<Thing>,
    /// Resumo curto (1-2 frases) para montar contexto de IA.
    #[serde(default)]
    pub summary: Option<String>,
    /// Tags livres para filtros rapidos (ex: ["batalha", "revelacao"]).
    #[serde(default)]
    pub tags: Vec<String>,
    /// Vetor semantico gerado por EmbeddingProvider.
    #[serde(default)]
    pub embedding: Option<Vec<f32>>,
}
