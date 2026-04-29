use anyhow::Result;
use async_trait::async_trait;
use serde::{de::DeserializeOwned, Serialize};
use surrealdb::sql::Thing;

/// Trait generica de CRUD para qualquer entidade narrativa.
/// Cada repositorio implementa esta trait para sua tabela.
#[async_trait]
pub trait Repository<T>: Send + Sync
where
    T: Serialize + DeserializeOwned + Send + Sync,
{
    /// Nome da tabela no SurrealDB.
    fn table(&self) -> &'static str;

    /// Cria um novo registro. Retorna a entidade com `id` preenchido.
    async fn create(&self, entity: T) -> Result<T>;

    /// Busca por ID. Retorna None se nao encontrado.
    async fn get(&self, id: &Thing) -> Result<Option<T>>;

    /// Substitui o registro inteiro. Retorna a entidade atualizada.
    async fn update(&self, id: &Thing, entity: T) -> Result<T>;

    /// Remove o registro. Silencioso se nao existir.
    async fn delete(&self, id: &Thing) -> Result<()>;

    /// Lista registros com paginacao simples.
    async fn list(&self, limit: usize, offset: usize) -> Result<Vec<T>>;
}
