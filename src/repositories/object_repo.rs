use anyhow::{anyhow, Result};
use async_trait::async_trait;
use surrealdb::sql::Thing;

use crate::{
    db::Database,
    models::narrative::object::Object,
    repositories::traits::Repository,
};

pub struct ObjectRepo {
    db: Database,
}

impl ObjectRepo {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Busca objetos pela localizacao atual.
    pub async fn find_by_location(&self, place_id: &Thing) -> Result<Vec<Object>> {
        let mut res = self
            .db
            .query("SELECT * FROM object WHERE location = $place")
            .bind(("place", place_id.clone()))
            .await?;
        Ok(res.take(0)?)
    }

    /// Busca objetos pertencentes a um personagem.
    pub async fn find_by_owner(&self, person_id: &Thing) -> Result<Vec<Object>> {
        let mut res = self
            .db
            .query("SELECT * FROM object WHERE owner = $owner")
            .bind(("owner", person_id.clone()))
            .await?;
        Ok(res.take(0)?)
    }

    /// Busca objetos por tag narrativa.
    pub async fn find_by_tag(&self, tag: &str) -> Result<Vec<Object>> {
        let mut res = self
            .db
            .query("SELECT * FROM object WHERE tags CONTAINS $tag")
            .bind(("tag", tag.to_string()))
            .await?;
        Ok(res.take(0)?)
    }
}

#[async_trait]
impl Repository<Object> for ObjectRepo {
    fn table(&self) -> &'static str {
        "object"
    }

    async fn create(&self, entity: Object) -> Result<Object> {
        let created: Option<Object> = self.db.create(self.table()).content(entity).await?;
        created.ok_or_else(|| anyhow!("Falha ao criar object"))
    }

    async fn get(&self, id: &Thing) -> Result<Option<Object>> {
        let mut _r = self.db.query("SELECT * FROM ONLY $id").bind(("id",id.clone())).await?; Ok(_r.take(0)?)
    }

    async fn update(&self, id: &Thing, entity: Object) -> Result<Object> {
        let mut _r = self.db.query("UPDATE ONLY $id CONTENT $data").bind(("id",id.clone())).bind(("data",entity)).await?; let updated: Option<Object> = _r.take(0)?;
        updated.ok_or_else(|| anyhow!("Object nao encontrado para update: {id}"))
    }

    async fn delete(&self, id: &Thing) -> Result<()> {
        self.db.query("DELETE $id").bind(("id",id.clone())).await?;
        Ok(())
    }

    async fn list(&self, limit: usize, offset: usize) -> Result<Vec<Object>> {
        let mut res = self
            .db
            .query("SELECT * FROM object LIMIT $limit START $offset")
            .bind(("limit", limit))
            .bind(("offset", offset))
            .await?;
        Ok(res.take(0)?)
    }
}
