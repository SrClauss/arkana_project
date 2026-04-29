use serde::{Deserialize, Serialize};
use surrealdb::sql::Thing;

use crate::models::narrative::consequence::ImpactRecord;

/// Personagem narrativo (protagonista, NPC, antagonista, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Person {
    #[serde(default)]
    pub id: Option<Thing>,
    pub name: String,
    pub role: PersonRole,
    /// Estado narrativo atual (ex: "ferido", "exilado", "morto").
    pub status: String,
    /// Objetos que o personagem carrega (referencias a Object).
    #[serde(default)]
    pub inventory: Vec<Thing>,
    /// Historico de impactos sofridos por Consequences.
    #[serde(default)]
    pub affected_by: Vec<ImpactRecord>,
    /// Descricao resumida para contexto de IA.
    #[serde(default)]
    pub summary: Option<String>,
    /// Tags narrativas (ex: ["antagonista", "mago", "traidor"]).
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum PersonRole {
    Player,
    Npc,
}
