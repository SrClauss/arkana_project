use serde::{Deserialize, Serialize};
use surrealdb::sql::Thing;

use crate::models::narrative::{
	choice::Choice,
	consequence::Consequence,
	event::Event,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
	pub id: Option<Thing>,
	pub event: Event,
	pub choice: Option<Choice>,
	pub consequence: Consequence,
}
