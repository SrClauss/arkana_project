use anyhow::Result;
use std::sync::Arc;
use surrealdb::{
    engine::local::{Db, RocksDb},
    Surreal,
};

pub type Database = Arc<Surreal<Db>>;

/// Conecta ao banco SurrealDB embedded (RocksDB) no caminho indicado.
/// Seleciona automaticamente o namespace e banco `narrative`.
/// Retorna um Arc compartilhavel entre threads.
pub async fn connect(path: &str) -> Result<Database> {
    let db = Surreal::new::<RocksDb>(path).await?;
    db.use_ns("narrative").use_db("narrative").await?;

    // Executa o schema DDL na inicializacao
    let schema = include_str!("schema.surql");
    db.query(schema).await?;

    tracing::info!("SurrealDB conectado em: {path}");
    Ok(Arc::new(db))
}

/// Conecta em memoria (util para testes).
pub async fn connect_mem() -> Result<Database> {
    use surrealdb::engine::local::Mem;
    let db = Surreal::new::<Mem>(()).await?;
    db.use_ns("narrative").use_db("narrative").await?;

    let schema = include_str!("schema.surql");
    db.query(schema).await?;

    Ok(Arc::new(db))
}
