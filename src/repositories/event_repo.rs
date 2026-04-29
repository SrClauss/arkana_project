use anyhow::{anyhow, Result};
use async_trait::async_trait;
use surrealdb::sql::Thing;

use crate::{
    db::Database,
    models::narrative::event::Event,
    repositories::traits::Repository,
};

pub struct EventRepo {
    db: Database,
}

impl EventRepo {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Retorna eventos que ocorreram em um lugar especifico.
    pub async fn find_by_place(&self, place_id: &Thing) -> Result<Vec<Event>> {
        let mut res = self
            .db
            .query("SELECT * FROM event WHERE place = $place")
            .bind(("place", place_id.clone()))
            .await?;
        Ok(res.take(0)?)
    }

    /// Retorna eventos por tag.
    pub async fn find_by_tag(&self, tag: &str) -> Result<Vec<Event>> {
        let mut res = self
            .db
            .query("SELECT * FROM event WHERE tags CONTAINS $tag")
            .bind(("tag", tag.to_string()))
            .await?;
        Ok(res.take(0)?)
    }

    /// Busca semantica por embedding (k vizinhos mais proximos).
    /// O vetor deve ter a mesma dimensao configurada no schema.
    pub async fn find_by_embedding(&self, vector: Vec<f32>, k: usize) -> Result<Vec<Event>> {
        let mut res = self
            .db
            .query("SELECT *, vector::distance::cosine(embedding, $vec) AS score FROM event WHERE embedding != NONE ORDER BY score LIMIT $k")
            .bind(("vec", vector))
            .bind(("k", k))
            .await?;
        Ok(res.take(0)?)
    }
}

#[async_trait]
impl Repository<Event> for EventRepo {
    fn table(&self) -> &'static str {
        "event"
    }

    async fn create(&self, entity: Event) -> Result<Event> {
        let created: Option<Event> = self.db.create(self.table()).content(entity).await?;
        created.ok_or_else(|| anyhow!("Falha ao criar event"))
    }

    async fn get(&self, id: &Thing) -> Result<Option<Event>> {
        let mut _r = self.db.query("SELECT * FROM ONLY $id").bind(("id",id.clone())).await?; Ok(_r.take(0)?)
    }

    async fn update(&self, id: &Thing, entity: Event) -> Result<Event> {
        let mut _r = self.db.query("UPDATE ONLY $id CONTENT $data").bind(("id",id.clone())).bind(("data",entity)).await?; let updated: Option<Event> = _r.take(0)?;
        updated.ok_or_else(|| anyhow!("Event nao encontrado para update: {id}"))
    }

    async fn delete(&self, id: &Thing) -> Result<()> {
        self.db.query("DELETE $id").bind(("id",id.clone())).await?;
        Ok(())
    }

    async fn list(&self, limit: usize, offset: usize) -> Result<Vec<Event>> {
        let mut res = self
            .db
            .query("SELECT * FROM event LIMIT $limit START $offset")
            .bind(("limit", limit))
            .bind(("offset", offset))
            .await?;
        Ok(res.take(0)?)
    }
}
