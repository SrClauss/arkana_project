use anyhow::{anyhow, Result};
use async_trait::async_trait;
use surrealdb::sql::Thing;

use crate::{
    db::Database,
    models::narrative::place::Place,
    repositories::traits::Repository,
};

pub struct PlaceRepo {
    db: Database,
}

impl PlaceRepo {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Expoe referencia ao banco para queries customizadas (ex: StoryService).
    pub fn db_ref(&self) -> &Database {
        &self.db
    }

    /// Busca lugares por tag narrativa.
    pub async fn find_by_tag(&self, tag: &str) -> Result<Vec<Place>> {
        let mut res = self
            .db
            .query("SELECT * FROM place WHERE tags CONTAINS $tag")
            .bind(("tag", tag.to_string()))
            .await?;
        Ok(res.take(0)?)
    }

    /// Conecta dois lugares bidirecionalmente no grafo.
    pub async fn connect(&self, a: &Thing, b: &Thing) -> Result<()> {
        self.db
            .query("RELATE $a->connected_to->$b SET bidirectional = true")
            .bind(("a", a.clone()))
            .bind(("b", b.clone()))
            .await?;
        self.db
            .query("RELATE $b->connected_to->$a SET bidirectional = true")
            .bind(("a", a.clone()))
            .bind(("b", b.clone()))
            .await?;
        Ok(())
    }

    /// Retorna lugares diretamente conectados a um lugar.
    pub async fn neighbors(&self, place_id: &Thing) -> Result<Vec<Place>> {
        let mut res = self
            .db
            .query("SELECT ->connected_to->place.* AS places FROM $id FETCH places")
            .bind(("id", place_id.clone()))
            .await?;
        Ok(res.take("places")?)
    }
}

#[async_trait]
impl Repository<Place> for PlaceRepo {
    fn table(&self) -> &'static str {
        "place"
    }

    async fn create(&self, entity: Place) -> Result<Place> {
        let created: Option<Place> = self.db.create(self.table()).content(entity).await?;
        created.ok_or_else(|| anyhow!("Falha ao criar place"))
    }

    async fn get(&self, id: &Thing) -> Result<Option<Place>> {
        let mut _r = self.db.query("SELECT * FROM ONLY $id").bind(("id",id.clone())).await?; Ok(_r.take(0)?)
    }

    async fn update(&self, id: &Thing, entity: Place) -> Result<Place> {
        let mut _r = self.db.query("UPDATE ONLY $id CONTENT $data").bind(("id",id.clone())).bind(("data",entity)).await?; let updated: Option<Place> = _r.take(0)?;
        updated.ok_or_else(|| anyhow!("Place nao encontrado para update: {id}"))
    }

    async fn delete(&self, id: &Thing) -> Result<()> {
        self.db.query("DELETE $id").bind(("id",id.clone())).await?;
        Ok(())
    }

    async fn list(&self, limit: usize, offset: usize) -> Result<Vec<Place>> {
        let mut res = self
            .db
            .query("SELECT * FROM place LIMIT $limit START $offset")
            .bind(("limit", limit))
            .bind(("offset", offset))
            .await?;
        Ok(res.take(0)?)
    }
}
