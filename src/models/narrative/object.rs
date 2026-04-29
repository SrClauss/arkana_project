use serde::{Deserialize, Serialize};
use surrealdb::sql::Thing;

use crate::models::narrative::consequence::ImpactRecord;

/// Objeto narrativo: item, animal ou estrutura que existe no mundo da historia.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Object {
    #[serde(default)]
    pub id: Option<Thing>,
    pub name: String,
    pub object_type: ObjectType,
    pub state: ObjectState,
    /// Personagem que possui este objeto (referencia a Person).
    #[serde(default)]
    pub owner: Option<Thing>,
    /// Lugar onde o objeto se encontra (referencia a Place).
    #[serde(default)]
    pub location: Option<Thing>,
    /// Historico de impactos sofridos por Consequences.
    #[serde(default)]
    pub affected_by: Vec<ImpactRecord>,
    /// Descricao resumida para contexto de IA.
    #[serde(default)]
    pub summary: Option<String>,
    /// Tags narrativas (ex: ["artefato", "magico", "maldito"]).
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ObjectType {
    Item,
    Animal {
        diet: String,
        is_hostile: bool,
    },
    StaticStructure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ObjectState {
    Intact,
    Broken,
    Domestic,
    Wild,
    Custom(String),
}

