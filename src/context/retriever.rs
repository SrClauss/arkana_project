use anyhow::Result;
use serde::{Deserialize, Serialize};
use surrealdb::sql::Thing;

use crate::{
    context::embedding::EmbeddingProvider,
    db::Database,
};

// ------------------------------------------------------------------
// Tipos de entrada e saida
// ------------------------------------------------------------------

/// Parametros para uma consulta de contexto narrativo.
#[derive(Debug, Clone)]
pub struct ContextQuery {
    /// Chains ou personagens de foco (ponto de partida do BFS).
    pub focus_ids: Vec<Thing>,
    /// Janela de tempo narrativo (time_offset minimo e maximo).
    pub time_window: Option<(u32, u32)>,
    /// Texto livre para busca semantica adicional.
    pub semantic_query: Option<String>,
    /// Numero maximo de chains no resultado.
    pub max_chains: usize,
    /// Profundidade maxima de saltos no grafo `leads_to`.
    pub graph_depth: u8,
}

impl Default for ContextQuery {
    fn default() -> Self {
        Self {
            focus_ids: vec![],
            time_window: None,
            semantic_query: None,
            max_chains: 10,
            graph_depth: 3,
        }
    }
}

/// Sumario compacto de uma Chain, seguro para incluir num prompt de LLM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainBrief {
    pub id: Thing,
    pub title: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Score de relevancia combinado (0.0 - 1.0). Maior = mais relevante.
    #[serde(default)]
    pub relevance: f32,
}

/// Sumario compacto de Person para contexto de IA.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonBrief {
    pub id: Thing,
    pub name: String,
    pub role: String,
    pub status: String,
    pub summary: Option<String>,
    pub tags: Vec<String>,
}

/// Sumario compacto de Place para contexto de IA.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaceBrief {
    pub id: Thing,
    pub name: String,
    pub status: String,
    pub summary: Option<String>,
    pub tags: Vec<String>,
}

/// Pacote de contexto narrativo pronto para ser serializado e enviado a um LLM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NarrativeContext {
    /// Chains mais relevantes para a query, ordenadas por relevancia.
    pub chains: Vec<ChainBrief>,
    /// Personagens envolvidos nas chains selecionadas.
    pub persons: Vec<PersonBrief>,
    /// Lugares onde os eventos ocorreram.
    pub places: Vec<PlaceBrief>,
    /// Flags de estado do mundo (ex: "dragon_dead" = true).
    pub world_flags: Vec<(String, bool)>,
}

// ------------------------------------------------------------------
// Retriever
// ------------------------------------------------------------------

/// Constroi NarrativeContext combinando BFS no grafo + busca semantica.
pub struct ContextRetriever {
    db: Database,
    embedder: Box<dyn EmbeddingProvider>,
}

impl ContextRetriever {
    pub fn new(db: Database, embedder: Box<dyn EmbeddingProvider>) -> Self {
        Self { db, embedder }
    }

    pub async fn retrieve(&self, query: ContextQuery) -> Result<NarrativeContext> {
        let mut chain_ids: Vec<Thing> = vec![];

        // 1. BFS a partir dos focus_ids via leads_to
        if !query.focus_ids.is_empty() {
            let bfs_ids = self.bfs_chains(&query.focus_ids, query.graph_depth).await?;
            chain_ids.extend(bfs_ids);
        }

        // 2. Busca semantica se semantic_query fornecida
        if let Some(ref text) = query.semantic_query {
            let semantic_ids = self.semantic_search(text, query.max_chains).await?;
            for id in semantic_ids {
                if !chain_ids.contains(&id) {
                    chain_ids.push(id);
                }
            }
        }

        // 3. Filtro por janela de tempo (filtramos via query após coleta)
        let chains = self.fetch_chain_briefs(&chain_ids, &query).await?;

        // 4. Rankeia e trunca
        let mut ranked = self.rank(chains, query.semantic_query.as_deref()).await?;
        ranked.truncate(query.max_chains);

        // 5. Coleta persons e places envolvidos nas chains selecionadas
        let selected_ids: Vec<Thing> = ranked.iter().map(|c| c.id.clone()).collect();
        let persons = self.fetch_persons_for_chains(&selected_ids).await?;
        let places = self.fetch_places_for_chains(&selected_ids).await?;

        // 6. World flags
        let world_flags = self.fetch_world_flags().await?;

        Ok(NarrativeContext {
            chains: ranked,
            persons,
            places,
            world_flags,
        })
    }

    // ------------------------------------------------------------------
    // Helpers privados
    // ------------------------------------------------------------------

    async fn bfs_chains(&self, roots: &[Thing], depth: u8) -> Result<Vec<Thing>> {
        let mut visited: Vec<Thing> = roots.to_vec();
        let mut frontier: Vec<Thing> = roots.to_vec();

        for _ in 0..depth {
            if frontier.is_empty() {
                break;
            }
            let mut next: Vec<Thing> = vec![];
            for node in &frontier {
                let mut res = self
                    .db
                    .query("SELECT VALUE ->leads_to->chain.id FROM $node FETCH chain")
                    .bind(("node", node.clone()))
                    .await?;
                let ids: Vec<Thing> = res.take(0).unwrap_or_default();
                for id in ids {
                    if !visited.contains(&id) {
                        visited.push(id.clone());
                        next.push(id);
                    }
                }
            }
            frontier = next;
        }

        // Remove os roots para nao duplicar com focus_ids
        Ok(visited.into_iter().filter(|id| !roots.contains(id)).collect())
    }

    async fn semantic_search(&self, text: &str, k: usize) -> Result<Vec<Thing>> {
        let vector = self.embedder.embed(text).await?;

        // Retorna apenas noop se vetor for zero (sem API configurada)
        if vector.iter().all(|v| *v == 0.0) {
            tracing::debug!("Semantic search ignorada: embedding noop (vetor zero).");
            return Ok(vec![]);
        }

        let mut res = self
            .db
            .query("SELECT id FROM chain WHERE embedding != NONE ORDER BY vector::distance::cosine(embedding, $vec) LIMIT $k")
            .bind(("vec", vector))
            .bind(("k", k))
            .await?;

        #[derive(Deserialize)]
        struct Row { id: Thing }
        use serde::Deserialize;
        let rows: Vec<Row> = res.take(0).unwrap_or_default();
        Ok(rows.into_iter().map(|r| r.id).collect())
    }

    async fn fetch_chain_briefs(
        &self,
        ids: &[Thing],
        query: &ContextQuery,
    ) -> Result<Vec<ChainBrief>> {
        if ids.is_empty() {
            // Sem foco: busca as chains mais recentes (Active primeiro)
            let mut res = self
                .db
                .query("SELECT id, title, summary, status, tags FROM chain ORDER BY status LIMIT $limit")
                .bind(("limit", query.max_chains * 2))
                .await?;
            return Ok(res.take(0).unwrap_or_default());
        }

        let mut briefs: Vec<ChainBrief> = vec![];
        for id in ids {
            let mut res = self
                .db
                .query("SELECT id, title, summary, status, tags FROM $id")
                .bind(("id", id.clone()))
                .await?;
            let rows: Vec<ChainBrief> = res.take(0).unwrap_or_default();
            briefs.extend(rows);
        }

        // Aplica filtro de janela de tempo se solicitado
        // (time_offset esta dentro do event embutido na chain)
        if let Some((t_min, t_max)) = query.time_window {
            let mut res = self
                .db
                .query("SELECT id FROM chain WHERE id IN $ids AND event.time_offset >= $min AND event.time_offset <= $max")
                .bind(("ids", ids.to_vec()))
                .bind(("min", t_min))
                .bind(("max", t_max))
                .await?;
            #[derive(serde::Deserialize)]
            struct Row { id: Thing }
            let rows: Vec<Row> = res.take(0).unwrap_or_default();
            let valid_ids: Vec<Thing> = rows.into_iter().map(|r| r.id).collect();
            return Ok(briefs.into_iter().filter(|b| valid_ids.contains(&b.id)).collect());

        }

        Ok(briefs)
    }

    async fn rank(&self, mut chains: Vec<ChainBrief>, _semantic_query: Option<&str>) -> Result<Vec<ChainBrief>> {
        // Pontuacao simples baseada em status:
        // Active = 1.0, Draft = 0.5, Resolved = 0.2
        for chain in &mut chains {
            chain.relevance = match chain.status.as_str() {
                "Active" => 1.0,
                "Draft" => 0.5,
                "Resolved" => 0.2,
                _ => 0.3,
            };
        }
        chains.sort_by(|a, b| b.relevance.partial_cmp(&a.relevance).unwrap());
        Ok(chains)
    }

    async fn fetch_persons_for_chains(&self, chain_ids: &[Thing]) -> Result<Vec<PersonBrief>> {
        if chain_ids.is_empty() {
            return Ok(vec![]);
        }
        let mut res = self
            .db
            .query("SELECT ->involves->person.* AS persons FROM $chains FETCH persons")
            .bind(("chains", chain_ids.to_vec()))
            .await?;
        Ok(res.take("persons").unwrap_or_default())
    }

    async fn fetch_places_for_chains(&self, chain_ids: &[Thing]) -> Result<Vec<PlaceBrief>> {
        if chain_ids.is_empty() {
            return Ok(vec![]);
        }
        let mut res = self
            .db
            .query("SELECT ->occurred_at->place.* AS places FROM (SELECT VALUE event FROM $chains) FETCH places")
            .bind(("chains", chain_ids.to_vec()))
            .await?;
        Ok(res.take("places").unwrap_or_default())
    }

    async fn fetch_world_flags(&self) -> Result<Vec<(String, bool)>> {
        #[derive(serde::Deserialize)]
        struct Flag {
            key: String,
            enabled: bool,
        }
        let mut res = self.db.query("SELECT key, enabled FROM world_flag").await?;
        let flags: Vec<Flag> = res.take(0).unwrap_or_default();
        Ok(flags.into_iter().map(|f| (f.key, f.enabled)).collect())
    }
}
