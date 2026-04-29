use anyhow::{anyhow, Result};
use async_trait::async_trait;
use surrealdb::sql::Thing;

use crate::{
    db::Database,
    models::narrative::consequence::{Change, Consequence, ImpactRecord},
    repositories::traits::Repository,
};

pub struct ConsequenceRepo {
    db: Database,
}

impl ConsequenceRepo {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Aplica cada Change da Consequence, mutando o estado das entidades
    /// afetadas e registrando o ImpactRecord em `affected_by`.
    pub async fn apply(&self, consequence: &Consequence) -> Result<()> {
        let consequence_id = consequence
            .id
            .as_ref()
            .ok_or_else(|| anyhow!("Consequence sem id nao pode ser aplicada"))?;

        let impact = ImpactRecord {
            consequence_id: consequence_id.clone(),
            event_summary: consequence.event_summary.clone().unwrap_or_default(),
        };

        for change in &consequence.changes {
            self.apply_change(change, &impact).await?;
        }
        Ok(())
    }

    async fn apply_change(&self, change: &Change, impact: &ImpactRecord) -> Result<()> {
        match change {
            Change::ModifyPerson { person_id, new_status } => {
                self.db
                    .query("UPDATE $id SET status = $status, affected_by += [$impact]")
                    .bind(("id", person_id.clone()))
                    .bind(("status", new_status.clone()))
                    .bind(("impact", impact.clone()))
                    .await?;
            }
            Change::ModifyPlace { place_id, new_state } => {
                self.db
                    .query("UPDATE $id SET status = $state, affected_by += [$impact]")
                    .bind(("id", place_id.clone()))
                    .bind(("state", new_state.clone()))
                    .bind(("impact", impact.clone()))
                    .await?;
            }
            Change::ModifyObject { object_id, new_state } => {
                let state_str = format!("{:?}", new_state);
                self.db
                    .query("UPDATE $id SET state = $state, affected_by += [$impact]")
                    .bind(("id", object_id.clone()))
                    .bind(("state", state_str))
                    .bind(("impact", impact.clone()))
                    .await?;
            }
            Change::ModifyParentEvent { event_id, new_description, unlock_choice } => {
                self.db
                    .query("UPDATE $id SET description = $desc")
                    .bind(("id", event_id.clone()))
                    .bind(("desc", new_description.clone()))
                    .await?;

                if let Some(choice_thing) = unlock_choice {
                    tracing::debug!(
                        "Choice desbloqueada pela consequence: {:?}",
                        choice_thing
                    );
                }
            }
            Change::WorldStateUpdate { key, enabled } => {
                // World flags sao armazenadas como registros na tabela world_flag
                self.db
                    .query("UPSERT world_flag:[$key] SET key = $key, enabled = $enabled")
                    .bind(("key", key.clone()))
                    .bind(("enabled", *enabled))
                    .await?;
            }
        }
        Ok(())
    }

    /// Retorna todas as consequences que afetaram uma entidade.
    pub async fn get_by_event(&self, event_id: &Thing) -> Result<Vec<Consequence>> {
        let mut res = self
            .db
            .query("SELECT * FROM consequence WHERE event_id = $event")
            .bind(("event", event_id.clone()))
            .await?;
        Ok(res.take(0)?)
    }
}

#[async_trait]
impl Repository<Consequence> for ConsequenceRepo {
    fn table(&self) -> &'static str {
        "consequence"
    }

    async fn create(&self, entity: Consequence) -> Result<Consequence> {
        let created: Option<Consequence> = self.db.create(self.table()).content(entity).await?;
        created.ok_or_else(|| anyhow!("Falha ao criar consequence"))
    }

    async fn get(&self, id: &Thing) -> Result<Option<Consequence>> {
        let mut _r = self.db.query("SELECT * FROM ONLY $id").bind(("id",id.clone())).await?; Ok(_r.take(0)?)
    }

    async fn update(&self, id: &Thing, entity: Consequence) -> Result<Consequence> {
        let mut _r = self.db.query("UPDATE ONLY $id CONTENT $data").bind(("id",id.clone())).bind(("data",entity)).await?; let updated: Option<Consequence> = _r.take(0)?;
        updated.ok_or_else(|| anyhow!("Consequence nao encontrada para update: {id}"))
    }

    async fn delete(&self, id: &Thing) -> Result<()> {
        self.db.query("DELETE $id").bind(("id",id.clone())).await?;
        Ok(())
    }

    async fn list(&self, limit: usize, offset: usize) -> Result<Vec<Consequence>> {
        let mut res = self
            .db
            .query("SELECT * FROM consequence LIMIT $limit START $offset")
            .bind(("limit", limit))
            .bind(("offset", offset))
            .await?;
        Ok(res.take(0)?)
    }
}
