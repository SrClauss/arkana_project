use anyhow::{anyhow, Result};
use async_trait::async_trait;
use surrealdb::sql::Thing;
use tracing::error;

use crate::{
    db::Database,
    models::narrative::chain::{Chain, ChainStatus},
    repositories::traits::Repository,
};

pub struct ChainRepo {
    db: Database,
}

impl ChainRepo {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Expoe a referencia ao banco para queries customizadas.
    pub fn db_ref(&self) -> &Database {
        &self.db
    }

    /// Retorna chains filhas diretas de uma chain pai.
    pub async fn get_children(&self, parent_id: &Thing) -> Result<Vec<Chain>> {
        let mut res = self
            .db
            .query("SELECT * FROM chain WHERE parent_chain = $parent")
            .bind(("parent", parent_id.clone()))
            .await?;
        Ok(res.take(0)?)
    }

    /// Retorna todas as chains raiz (sem pai) de um status especifico.
    pub async fn get_roots(&self, status: ChainStatus) -> Result<Vec<Chain>> {
        let status_str = format!("{:?}", status);
        let mut res = self
            .db
            .query("SELECT * FROM chain WHERE parent_chain = NONE AND status = $status")
            .bind(("status", status_str))
            .await?;
        Ok(res.take(0)?)
    }

    /// Retorna chains que envolvem um personagem (via relacao `involves`).
    pub async fn get_by_person(&self, person_id: &Thing) -> Result<Vec<Chain>> {
        let mut res = self
            .db
            .query("SELECT <-involves<-chain.* AS chains FROM $person FETCH chains")
            .bind(("person", person_id.clone()))
            .await?;
        Ok(res.take("chains")?)
    }

    /// Busca semantica por embedding (k vizinhos mais proximos).
    pub async fn find_by_embedding(&self, vector: Vec<f32>, k: usize) -> Result<Vec<Chain>> {
        let mut res = self
            .db
            .query("SELECT *, vector::distance::cosine(embedding, $vec) AS score FROM chain WHERE embedding != NONE ORDER BY score LIMIT $k")
            .bind(("vec", vector))
            .bind(("k", k))
            .await?;
        Ok(res.take(0)?)
    }

    /// Busca chains por tag.
    pub async fn find_by_tag(&self, tag: &str) -> Result<Vec<Chain>> {
        let mut res = self
            .db
            .query("SELECT * FROM chain WHERE tags CONTAINS $tag")
            .bind(("tag", tag.to_string()))
            .await?;
        Ok(res.take(0)?)
    }

    /// Altera o status de uma chain.
    pub async fn set_status(&self, id: &Thing, status: ChainStatus) -> Result<()> {
        let status_str = format!("{:?}", status);
        self.db
            .query("UPDATE $id SET status = $status")
            .bind(("id", id.clone()))
            .bind(("status", status_str))
            .await?;
        Ok(())
    }
}

#[async_trait]
impl Repository<Chain> for ChainRepo {
    fn table(&self) -> &'static str {
        "chain"
    }

    async fn create(&self, entity: Chain) -> Result<Chain> {
        let mut res = self
            .db
            .query("CREATE chain CONTENT $data RETURN AFTER")
            .bind(("data", entity))
            .await
            .map_err(|e| {
                error!(
                    table = self.table(),
                    error = %e,
                    "[ChainRepo] Erro ao inserir no SurrealDB (CREATE query)"
                );
                anyhow!("SurrealDB create chain falhou: {e}")
            })?;
        let created: Option<Chain> = res.take(0).map_err(|e| {
            error!(error = %e, "[ChainRepo] Falha ao desserializar Chain criada");
            anyhow!("Falha ao desserializar chain criada: {e}")
        })?;
        created.ok_or_else(|| anyhow!("Falha ao criar chain: resultado vazio"))
    }

    async fn get(&self, id: &Thing) -> Result<Option<Chain>> {
        let mut _r = self.db.query("SELECT * FROM ONLY $id").bind(("id",id.clone())).await?; Ok(_r.take(0)?)
    }

    async fn update(&self, id: &Thing, entity: Chain) -> Result<Chain> {
        let mut _r = self.db.query("UPDATE ONLY $id CONTENT $data").bind(("id",id.clone())).bind(("data",entity)).await?; let updated: Option<Chain> = _r.take(0)?;
        updated.ok_or_else(|| anyhow!("Chain nao encontrada para update: {id}"))
    }

    async fn delete(&self, id: &Thing) -> Result<()> {
        self.db.query("DELETE $id").bind(("id",id.clone())).await?;
        Ok(())
    }

    async fn list(&self, limit: usize, offset: usize) -> Result<Vec<Chain>> {
        let mut res = self
            .db
            .query("SELECT * FROM chain LIMIT $limit START $offset")
            .bind(("limit", limit))
            .bind(("offset", offset))
            .await?;
        Ok(res.take(0)?)
    }
}
