use serde::{Deserialize, Serialize};
use surrealdb::sql::Thing;

use crate::models::narrative::object::ObjectState;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Consequence {
	#[serde(default)]
	pub id: Option<Thing>,
	/// ID do evento que originou esta consequencia.
	/// Option porque quando embutido dentro de Chain (objeto inline)
	/// o SurrealDB nao retorna record-links como Thing — use Some apenas
	/// para Consequence persistida como tabela separada.
	#[serde(default)]
	pub event_id: Option<Thing>,
	/// Option para nao quebrar ao deserializar da tabela chain (objeto inline).
	#[serde(default)]
	pub event_summary: Option<String>,
	#[serde(default)]
	pub changes: Vec<Change>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Change {
	ModifyPerson {
		person_id: Thing,
		new_status: String,
	},
	ModifyPlace {
		place_id: Thing,
		new_state: String,
	},
	ModifyObject {
		object_id: Thing,
		new_state: ObjectState,
	},
	ModifyParentEvent {
		event_id: Thing,
		new_description: String,
		unlock_choice: Option<Thing>,
	},
	WorldStateUpdate {
		key: String,
		enabled: bool,
	},
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactRecord {
	pub consequence_id: Thing,
	pub event_summary: String,
}
