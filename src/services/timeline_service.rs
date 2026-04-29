use anyhow::Result;
use surrealdb::sql::Thing;

use crate::{
    db::Database,
    models::narrative::time::Timeline,
};

/// Servico de linha do tempo: reconstroi o tempo acumulado de um arco
/// atraves de queries no grafo (sem recursao em memoria).
pub struct TimelineService {
    db: Database,
}

impl TimelineService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    /// Calcula o tempo narrativo total acumulado desde a chain raiz ate
    /// a chain alvo, somando `event.time_offset` ao longo do caminho.
    pub async fn total_for_chain(&self, chain_id: &Thing) -> Result<u32> {
        // Sobe a arvore de parent_chain ate encontrar a raiz
        let mut timeline = Timeline::default();
        let mut current_id = chain_id.clone();

        loop {
            #[derive(serde::Deserialize)]
            struct Row {
                time_offset: u32,
                parent_chain: Option<Thing>,
            }

            let mut res = self
                .db
                .query("SELECT event.time_offset AS time_offset, parent_chain FROM $id")
                .bind(("id", current_id.clone()))
                .await?;

            let row: Option<Row> = res.take(0)?;
            match row {
                None => break,
                Some(r) => {
                    timeline.advance_by(r.time_offset);
                    match r.parent_chain {
                        Some(parent) => current_id = parent,
                        None => break,
                    }
                }
            }
        }

        Ok(timeline.elapsed)
    }

    /// Retorna o tempo de cada chain em um arco, ordenado do mais antigo
    /// para o mais recente.
    pub async fn timeline_for_arc(&self, root_chain_id: &Thing) -> Result<Vec<(Thing, u32)>> {
        #[derive(serde::Deserialize)]
        struct Row {
            id: Thing,
            time_offset: u32,
        }

        // Busca todos os descendentes via parent_chain recursivo
        let mut res = self
            .db
            .query(
                "SELECT id, event.time_offset AS time_offset FROM chain
                 WHERE id = $root OR parent_chain = $root
                 ORDER BY event.time_offset ASC",
            )
            .bind(("root", root_chain_id.clone()))
            .await?;

        let rows: Vec<Row> = res.take(0)?;
        let mut accumulated: u32 = 0;
        let result = rows
            .into_iter()
            .map(|r| {
                accumulated = accumulated.saturating_add(r.time_offset);
                (r.id, accumulated)
            })
            .collect();

        Ok(result)
    }
}
