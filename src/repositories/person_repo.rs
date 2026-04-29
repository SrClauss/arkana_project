use anyhow::{anyhow, Result};
use async_trait::async_trait;
use surrealdb::sql::Thing;

use crate::{
    db::Database,
    models::narrative::person::Person,
    repositories::traits::Repository,
};

pub struct PersonRepo {
    db: Database,
}

impl PersonRepo {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Busca pessoas por tag narrativa.
    pub async fn find_by_tag(&self, tag: &str) -> Result<Vec<Person>> {
        let mut res = self
            .db
            .query("SELECT * FROM person WHERE tags CONTAINS $tag")
            .bind(("tag", tag.to_string()))
            .await?;
        Ok(res.take(0)?)
    }

    /// Busca pessoas cujo status contem a substring fornecida.
    pub async fn find_by_status(&self, status_fragment: &str) -> Result<Vec<Person>> {
        let mut res = self
            .db
            .query("SELECT * FROM person WHERE string::contains(status, $s)")
            .bind(("s", status_fragment.to_string()))
            .await?;
        Ok(res.take(0)?)
    }
}

#[async_trait]
impl Repository<Person> for PersonRepo {
    fn table(&self) -> &'static str {
        "person"
    }

    async fn create(&self, entity: Person) -> Result<Person> {
        let created: Option<Person> = self.db.create(self.table()).content(entity).await?;
        created.ok_or_else(|| anyhow!("Falha ao criar person"))
    }

    async fn get(&self, id: &Thing) -> Result<Option<Person>> {
        let mut _r = self.db.query("SELECT * FROM ONLY $id").bind(("id",id.clone())).await?; Ok(_r.take(0)?)
    }

    async fn update(&self, id: &Thing, entity: Person) -> Result<Person> {
        let mut _r = self.db.query("UPDATE ONLY $id CONTENT $data").bind(("id",id.clone())).bind(("data",entity)).await?; let updated: Option<Person> = _r.take(0)?;
        updated.ok_or_else(|| anyhow!("Person nao encontrada para update: {id}"))
    }

    async fn delete(&self, id: &Thing) -> Result<()> {
        self.db.query("DELETE $id").bind(("id",id.clone())).await?;
        Ok(())
    }

    async fn list(&self, limit: usize, offset: usize) -> Result<Vec<Person>> {
        let mut res = self
            .db
            .query("SELECT * FROM person LIMIT $limit START $offset")
            .bind(("limit", limit))
            .bind(("offset", offset))
            .await?;
        Ok(res.take(0)?)
    }
}
