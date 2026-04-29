use anyhow::Result;
use surrealdb::sql::Thing;

use crate::db::Database;

/// Operacoes de grafo usando RELATE nativo do SurrealDB.
/// Todas as relacoes sao direcionadas: `from -> relation -> to`.
pub struct GraphRepo {
    db: Database,
}

impl GraphRepo {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    // ------------------------------------------------------------------
    // Relacoes de presenca / envolvimento
    // ------------------------------------------------------------------

    /// chain -[involves]-> person: registra que um personagem aparece na cena.
    pub async fn chain_involves_person(&self, chain: &Thing, person: &Thing) -> Result<()> {
        self.db
            .query("RELATE $chain->involves->$person")
            .bind(("chain", chain.clone()))
            .bind(("person", person.clone()))
            .await?;
        Ok(())
    }

    /// event -[occurred_at]-> place: registra onde um evento aconteceu.
    pub async fn event_occurred_at(&self, event: &Thing, place: &Thing) -> Result<()> {
        self.db
            .query("RELATE $event->occurred_at->$place")
            .bind(("event", event.clone()))
            .bind(("place", place.clone()))
            .await?;
        Ok(())
    }

    // ------------------------------------------------------------------
    // Causalidade
    // ------------------------------------------------------------------

    /// consequence -[caused_by]-> event: rastreabilidade de causa e efeito.
    pub async fn consequence_caused_by(&self, consequence: &Thing, event: &Thing) -> Result<()> {
        self.db
            .query("RELATE $consequence->caused_by->$event")
            .bind(("consequence", consequence.clone()))
            .bind(("event", event.clone()))
            .await?;
        Ok(())
    }

    /// consequence -[affected]-> entidade (person|place|object).
    pub async fn consequence_affected(&self, consequence: &Thing, target: &Thing) -> Result<()> {
        self.db
            .query("RELATE $consequence->affected->$target")
            .bind(("consequence", consequence.clone()))
            .bind(("target", target.clone()))
            .await?;
        Ok(())
    }

    // ------------------------------------------------------------------
    // Navegacao narrativa
    // ------------------------------------------------------------------

    /// chain -[leads_to]-> chain: a escolha desta chain leva para outra.
    pub async fn chain_leads_to(&self, from: &Thing, to: &Thing) -> Result<()> {
        self.db
            .query("RELATE $from->leads_to->$to")
            .bind(("from", from.clone()))
            .bind(("to", to.clone()))
            .await?;
        Ok(())
    }

    // ------------------------------------------------------------------
    // BFS / Traversal
    // ------------------------------------------------------------------

    /// Retorna IDs de chains alcancaveis a partir de um conjunto de nos raiz,
    /// em ate `depth` saltos pelas relacoes `leads_to` e `involves` (inverso).
    pub async fn reachable_chains(
        &self,
        roots: &[Thing],
        depth: u8,
    ) -> Result<Vec<Thing>> {
        // SurrealQL: percorre leads_to e a aresta inversa involves ate depth saltos
        let depth_usize = depth as usize;
        let mut res = self
            .db
            .query(
                "SELECT id FROM chain WHERE id INSIDE (
                    SELECT VALUE ->leads_to->(chain LIMIT 100)
                    FROM $roots
                    LIMIT $depth
                )",
            )
            .bind(("roots", roots.to_vec()))
            .bind(("depth", depth_usize))
            .await?;

        #[derive(serde::Deserialize)]
        struct Row {
            id: Thing,
        }
        let rows: Vec<Row> = res.take(0)?;
        Ok(rows.into_iter().map(|r| r.id).collect())
    }
}
