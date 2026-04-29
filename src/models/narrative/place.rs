use serde::{Deserialize, Serialize};
use surrealdb::sql::Thing;

use crate::models::narrative::consequence::ImpactRecord;

/// Localizacao narrativa: lugar fisico ou abstrato onde eventos ocorrem.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Place {
    #[serde(default)]
    pub id: Option<Thing>,
    pub name: String,
    pub category: PlaceCategory,
    /// Estado narrativo atual (ex: "destruido", "sitiado", "abandonado").
    pub status: String,
    /// Grafo de lugares conectados (arestas connected_to no SurrealDB).
    #[serde(default)]
    pub connected_places: Vec<Thing>,
    /// Historico de impactos sofridos por Consequences.
    #[serde(default)]
    pub affected_by: Vec<ImpactRecord>,
    /// Descricao resumida para contexto de IA.
    #[serde(default)]
    pub summary: Option<String>,
    /// Tags narrativas (ex: ["dungeon", "cidade", "perigoso"]).
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum PlaceCategory {
    MapNode,
    Liminal,
}
