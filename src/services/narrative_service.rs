use anyhow::{anyhow, Result};
use surrealdb::sql::Thing;

use crate::{
    models::narrative::{
        chain::{Chain, ChainStatus},
        choice::Choice,
        consequence::Consequence,
        event::Event,
    },
    repositories::{
        chain_repo::ChainRepo,
        consequence_repo::ConsequenceRepo,
        graph_repo::GraphRepo,
        traits::Repository,
    },
};

/// Servico narrativo: encapsula regras de negocio de avanco da historia.
/// Separa a logica de "o que acontece" da persistencia pura (repositorios).
pub struct NarrativeService {
    chain_repo: ChainRepo,
    consequence_repo: ConsequenceRepo,
    graph_repo: GraphRepo,
}

impl NarrativeService {
    pub fn new(
        chain_repo: ChainRepo,
        consequence_repo: ConsequenceRepo,
        graph_repo: GraphRepo,
    ) -> Self {
        Self { chain_repo, consequence_repo, graph_repo }
    }

    /// Avanca a narrativa: dado uma chain atual e uma choice,
    /// valida os requirements, aplica as consequences e cria a proxima chain filha.
    ///
    /// Retorna a nova chain criada.
    pub async fn advance(
        &self,
        current_chain_id: &Thing,
        choice: Choice,
        next_event: Event,
        next_consequence: Consequence,
        next_title: String,
    ) -> Result<Chain> {
        // 1. Carrega a chain atual
        let current = self
            .chain_repo
            .get(current_chain_id)
            .await?
            .ok_or_else(|| anyhow!("Chain nao encontrada: {current_chain_id}"))?;

        // 2. Valida que a choice pertence a esta chain
        if let Some(ref current_choice) = current.choice {
            if current_choice.target_chain != choice.target_chain {
                anyhow::bail!(
                    "A choice fornecida nao corresponde a choice desta chain."
                );
            }
        } else {
            anyhow::bail!("Esta chain nao possui choices disponíveis.");
        }

        // 3. Aplica as consequences da chain atual
        let consequence_with_id = self.consequence_repo.create(next_consequence).await?;
        if let Some(ref cid) = consequence_with_id.id {
            self.consequence_repo.apply(&consequence_with_id).await?;

            // Aresta de causalidade no grafo
            if let Some(ref eid) = current.event.id {
                self.graph_repo.consequence_caused_by(cid, eid).await?;
            }
        }

        // 4. Marca chain atual como Resolved
        self.chain_repo
            .set_status(current_chain_id, ChainStatus::Resolved)
            .await?;

        // 5. Cria a nova chain filha
        let next_chain = Chain {
            id: None,
            title: next_title,
            event: next_event,
            choice: None,
            consequence: consequence_with_id,
            parent_chain: Some(current_chain_id.clone()),
            status: ChainStatus::Active,
            summary: None,
            tags: vec![],
            embedding: None,
            scene_choices: vec![],
            auto_choice: None,
            prologue: None,
            author_style: Default::default(),
        };

        let created = self.chain_repo.create(next_chain).await?;

        // 6. Aresta de navegacao no grafo
        if let Some(ref new_id) = created.id {
            self.graph_repo
                .chain_leads_to(current_chain_id, new_id)
                .await?;
        }

        Ok(created)
    }

    /// Abre um novo arco narrativo (chain raiz, sem pai).
    pub async fn begin_arc(&self, chain: Chain) -> Result<Chain> {
        let created = self.chain_repo.create(chain).await?;
        tracing::info!(
            "Novo arco iniciado: {:?} - {}",
            created.id,
            created.title
        );
        Ok(created)
    }

    /// Marca um arco como resolvido manualmente (sem avanco de choice).
    pub async fn resolve_arc(&self, chain_id: &Thing) -> Result<()> {
        self.chain_repo
            .set_status(chain_id, ChainStatus::Resolved)
            .await
    }
}
