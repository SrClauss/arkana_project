use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use surrealdb::sql::Thing;
use tracing::{debug, error, info, warn};

use crate::{
    ai::{
        author_style::AuthorStyle,
        gemini::GeminiClient,
        prompts::{
            build_choices_regen_prompt, build_continuation_prompt, build_premise_prompt,
            ChoicesOnlyResponse, GeminiSceneResponse, CHOICES_REGEN_SYSTEM_PROMPT,
            PROLOGUE_SYSTEM_PROMPT, SYSTEM_PROMPT,
        },
    },
    context::retriever::{ContextQuery, ContextRetriever},
    models::narrative::{
        chain::{Chain, ChainStatus},
        consequence::Consequence,
        event::Event,
    },
    repositories::{
        chain_repo::ChainRepo,
        graph_repo::GraphRepo,
        place_repo::PlaceRepo,
        traits::Repository,
    },
};

// ---------------------------------------------------------------------------
// Tipos publicos da camada de historia
// ---------------------------------------------------------------------------

/// Uma cena da historia pronta para ser exibida na UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryScene {
    /// ID da Chain que representa esta cena no grafo.
    pub chain_id: String,
    /// Titulo da cena (gerado a partir da premissa ou do resumo).
    pub title: String,
    /// Texto narrativo completo da cena.
    pub scene_text: String,
    /// 3 choices apresentadas ao usuario.
    pub choices: Vec<String>,
    /// Resumo de 1 frase para o historico.
    pub summary: String,
    /// Tags narrativas.
    pub tags: Vec<String>,
    /// Indica se esta e a cena raiz (primeira da historia).
    pub is_root: bool,
    /// Quando o destino decide: indice (0/1/2) da choice automatica. None = jogador decide.
    pub auto_choice: Option<u8>,
    /// Prologo expansivo — presente apenas na cena de abertura.
    pub prologue: Option<String>,
}

/// Resumo de uma historia existente para listagem na index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorySummary {
    pub chain_id: String,
    pub title: String,
    pub summary: Option<String>,
    pub tags: Vec<String>,
    pub has_prologue: bool,
}

/// Um item do historico — versao compacta de StoryScene para sidebar.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub chain_id: String,
    pub title: String,
    pub summary: String,
    pub choice_made: Option<String>,
}

// ---------------------------------------------------------------------------
// StoryService
// ---------------------------------------------------------------------------

pub struct StoryService {
    gemini: Arc<GeminiClient>,
    prologue_gemini: Arc<GeminiClient>,
    chain_repo: Arc<ChainRepo>,
    place_repo: Arc<PlaceRepo>,
    graph_repo: Arc<GraphRepo>,
    retriever: Arc<ContextRetriever>,
}

impl StoryService {
    pub fn new(
        gemini: Arc<GeminiClient>,
        prologue_gemini: Arc<GeminiClient>,
        chain_repo: Arc<ChainRepo>,
        place_repo: Arc<PlaceRepo>,
        graph_repo: Arc<GraphRepo>,
        retriever: Arc<ContextRetriever>,
    ) -> Self {
        Self { gemini, prologue_gemini, chain_repo, place_repo, graph_repo, retriever }
    }

    // -----------------------------------------------------------------------
    // Iniciar historia
    // -----------------------------------------------------------------------

    /// Cria a historia do zero a partir de uma premissa e perspectiva narrativa.
    /// `perspective`: ex. "narrador onisciente", "Kael" (nome do personagem), etc.
    pub async fn start_story(&self, premise: &str, perspective: &str, author_style: AuthorStyle) -> Result<StoryScene> {
        info!(premise_chars = premise.len(), perspective = %perspective, author = %author_style.label(), "[StoryService] Iniciando nova historia");
        debug!("[StoryService] premise = {premise}");

        let user_prompt = build_premise_prompt(premise, perspective, &author_style);

        let raw = self
            .prologue_gemini
            .generate(PROLOGUE_SYSTEM_PROMPT, &user_prompt)
            .await
            .context("Gemini falhou ao gerar prologo inicial")?;

        info!(raw_chars = raw.len(), "[StoryService] Resposta bruta recebida do Gemini");
        debug!("[StoryService] raw_gemini_response = {raw}");

        let response = self.parse_gemini_response(&raw)?;
        info!(
            summary = %response.summary,
            choices_count = response.choices.len(),
            tags = ?response.tags,
            "[StoryService] Resposta parseada com sucesso"
        );

        // Cria um lugar placeholder para a cena raiz
        let place_id = self.get_or_create_default_place().await?;

        let title = format!(
            "Capitulo 1 — {}",
            response.summary.chars().take(50).collect::<String>()
        );

        let chain = Chain {
            id: None,
            title: title.clone(),
            event: Event {
                id: None,
                description: response.scene.clone(),
                place: Some(place_id),
                time_offset: 0,
                sub_chain: None,
                summary: Some(response.summary.clone()),
                tags: response.tags.clone(),
                embedding: None,
            },
            choice: None,
            consequence: Consequence {
                id: None,
                event_id: None,
                event_summary: Some(response.summary.clone()),
                changes: vec![],
            },
            parent_chain: None,
            status: ChainStatus::Active,
            summary: Some(response.summary.clone()),
            tags: response.tags.clone(),
            embedding: None,
            scene_choices: response.choices.clone(),
            auto_choice: response.auto_choice,
            prologue: response.prologue.clone(),
            author_style,
        };

        let saved = self
            .chain_repo
            .create(chain)
            .await
            .context("Falha ao salvar chain raiz no banco")?;

        let chain_id = saved
            .id
            .as_ref()
            .map(thing_to_string)
            .ok_or_else(|| anyhow!("Chain salva sem ID"))?;

        Ok(StoryScene {
            chain_id,
            title,
            scene_text: response.scene,
            choices: response.choices,
            summary: response.summary,
            tags: response.tags,
            is_root: true,
            auto_choice: response.auto_choice,
            prologue: response.prologue,
        })
    }

    // -----------------------------------------------------------------------
    // Continuar historia
    // -----------------------------------------------------------------------

    /// Dado o ID da chain atual e o indice da choice escolhida (0-2),
    /// gera a proxima cena e persiste a nova Chain filha.
    /// Dado o ID da chain atual e o indice da choice escolhida (0-2),
    /// gera a proxima cena e persiste a nova Chain filha.
    pub async fn continue_story(
        &self,
        current_chain_id_str: &str,
        choice_index: usize,
        choices: &[String],
        author_style: AuthorStyle,
    ) -> Result<StoryScene> {
        let choice_text = choices
            .get(choice_index)
            .ok_or_else(|| anyhow!("Indice de choice invalido: {choice_index}"))?
            .clone();
        self.continue_story_with_text(current_chain_id_str, &choice_text, author_style).await
    }

    /// Versao que recebe diretamente o texto da escolha (usado para acao livre do jogador).
    pub async fn continue_story_with_text(
        &self,
        current_chain_id_str: &str,
        choice_text: &str,
        author_style: AuthorStyle,
    ) -> Result<StoryScene> {
        info!(
            chain_id = %current_chain_id_str,
            choice = %choice_text,
            author = %author_style.label(),
            "[StoryService] Continuando historia"
        );

        // Recupera context narrativo a partir da chain atual
        let current_thing = parse_thing(current_chain_id_str)?;
        let context = self
            .retriever
            .retrieve(ContextQuery {
                focus_ids: vec![current_thing.clone()],
                max_chains: 8,
                graph_depth: 4,
                ..Default::default()
            })
            .await
            .context("Falha ao recuperar contexto narrativo")?;

        info!(
            chains_in_context = context.chains.len(),
            persons_in_context = context.persons.len(),
            places_in_context = context.places.len(),
            "[StoryService] Contexto narrativo recuperado"
        );

        let user_prompt = build_continuation_prompt(&context, &choice_text, &author_style);

        let raw = self
            .gemini
            .generate(SYSTEM_PROMPT, &user_prompt)
            .await
            .context("Gemini falhou ao gerar continuacao")?;

        info!(raw_chars = raw.len(), "[StoryService] Resposta bruta da continuacao recebida");
        debug!("[StoryService] raw_continuation = {raw}");

        let response = self.parse_gemini_response(&raw)?;
        info!(
            summary = %response.summary,
            "[StoryService] Continuacao parseada com sucesso"
        );

        // Descobre a profundidade para numerar o capitulo
        debug!("[StoryService] Calculando profundidade da chain...");
        let depth = self.chain_depth(&current_thing).await.unwrap_or(0);
        debug!(depth, "[StoryService] Profundidade calculada");
        let title = format!(
            "Capitulo {} — {}",
            depth + 2,
            response.summary.chars().take(50).collect::<String>()
        );

        debug!("[StoryService] Buscando/criando place padrao...");
        let place_id = self.get_or_create_default_place().await?;
        debug!("[StoryService] Place padrao obtido: {:?}", place_id);

        let chain = Chain {
            id: None,
            title: title.clone(),
            event: Event {
                id: None,
                description: response.scene.clone(),
                place: Some(place_id),
                time_offset: depth as u32 + 1,
                sub_chain: None,
                summary: Some(response.summary.clone()),
                tags: response.tags.clone(),
                embedding: None,
            },
            choice: None,
            consequence: Consequence {
                id: None,
                event_id: None,
                event_summary: Some(format!("Escolha: {choice_text}")),
                changes: vec![],
            },
            parent_chain: Some(current_thing.clone()),
            status: ChainStatus::Active,
            summary: Some(response.summary.clone()),
            tags: response.tags.clone(),
            embedding: None,
            scene_choices: response.choices.clone(),
            auto_choice: response.auto_choice,
            prologue: None,
            author_style,
        };

        debug!("[StoryService] Salvando chain filha no DB...");
        let saved = self
            .chain_repo
            .create(chain)
            .await
            .context("Falha ao salvar chain filha no banco")?;
        debug!("[StoryService] Chain filha salva: {:?}", saved.id);

        let new_id = saved
            .id
            .as_ref()
            .ok_or_else(|| anyhow!("Chain salva sem ID"))?;

        // Aresta de navegacao no grafo (nao-fatal — o jogo avanca mesmo sem a aresta)
        if let Err(e) = self.graph_repo.chain_leads_to(&current_thing, new_id).await {
            warn!(error = %e, "[StoryService] Falha ao criar aresta leads_to (nao fatal)");
        }

        // Marca a chain anterior como Resolved (nao-fatal)
        if let Err(e) = self.chain_repo.set_status(&current_thing, ChainStatus::Resolved).await {
            warn!(error = %e, "[StoryService] Falha ao marcar chain como Resolved (nao fatal)");
        }

        let chain_id = thing_to_string(new_id);

        Ok(StoryScene {
            chain_id,
            title,
            scene_text: response.scene,
            choices: response.choices,
            summary: response.summary,
            tags: response.tags,
            is_root: false,
            auto_choice: response.auto_choice,
            prologue: None,
        })
    }

    // -----------------------------------------------------------------------
    // Historico
    // -----------------------------------------------------------------------

    /// Reconstroi a lista de cenas anteriores subindo pelo parent_chain.
    /// Retorna do mais antigo ao mais recente (excluindo a cena atual).
    pub async fn get_history(&self, chain_id_str: &str) -> Result<Vec<HistoryItem>> {
        let mut items: Vec<HistoryItem> = vec![];
        let mut current = parse_thing(chain_id_str)?;

        loop {
            let chain = match self.chain_repo.get(&current).await? {
                Some(c) => c,
                None => break,
            };

            let parent = chain.parent_chain.clone();

            items.push(HistoryItem {
                chain_id: thing_to_string(&current),
                title: chain.title.clone(),
                summary: chain
                    .summary
                    .clone()
                    .unwrap_or_else(|| chain.title.clone()),
                choice_made: chain
                    .consequence
                    .event_summary
                    .as_deref()
                    .and_then(|s| s.strip_prefix("Escolha: "))
                    .map(|s| s.to_string()),
            });

            match parent {
                Some(p) => current = p,
                None => break,
            }
        }

        // A query sobe do mais recente ao mais antigo — inverte
        items.reverse();
        // Remove o ultimo (cena atual — ja exibida separadamente)
        if items.len() > 1 {
            items.pop();
        } else {
            items.clear();
        }

        Ok(items)
    }

    // -----------------------------------------------------------------------
    // Helpers privados
    // -----------------------------------------------------------------------

    fn parse_gemini_response(&self, raw: &str) -> Result<GeminiSceneResponse> {
        debug!("[StoryService] Tentando parse direto do JSON");

        match serde_json::from_str::<GeminiSceneResponse>(raw) {
            Ok(r) => {
                debug!("[StoryService] Parse direto OK");
                Ok(r)
            }
            Err(direct_err) => {
                warn!(
                    error = %direct_err,
                    raw_preview = %&raw.chars().take(300).collect::<String>(),
                    "[StoryService] Parse direto falhou — tentando remover wrapper markdown"
                );

                // Remove possivel ```json ... ``` que o modelo insira mesmo instruido
                let clean = raw
                    .trim()
                    .trim_start_matches("```json")
                    .trim_start_matches("```")
                    .trim_end_matches("```")
                    .trim();

                serde_json::from_str::<GeminiSceneResponse>(clean).map_err(|clean_err| {
                    error!(
                        direct_error = %direct_err,
                        clean_error = %clean_err,
                        raw_full = %raw,
                        clean_attempt = %clean,
                        "[StoryService] FALHA TOTAL no parse da resposta do Gemini"
                    );
                    anyhow!(
                        "Gemini nao retornou JSON valido.\n\
                         Erro no JSON direto: {direct_err}\n\
                         Erro apos limpeza markdown: {clean_err}\n\
                         Texto recebido (primeiros 500 chars): {}",
                        raw.chars().take(500).collect::<String>()
                    )
                })
            }
        }
    }

    async fn get_or_create_default_place(&self) -> Result<Thing> {
        use crate::models::narrative::place::{Place, PlaceCategory};

        let existing: Vec<serde_json::Value> = {
            let mut r = self
                .place_repo
                .db_ref()
                .query("SELECT id FROM place WHERE name = 'Mundo' LIMIT 1")
                .await?;
            r.take(0).unwrap_or_default()
        };

        if let Some(val) = existing.first() {
            if let Some(id_str) = val.get("id").and_then(|v| v.as_str()) {
                if let Ok(t) = parse_thing(id_str) {
                    return Ok(t);
                }
            }
        }

        let place = Place {
            id: None,
            name: "Mundo".into(),
            category: PlaceCategory::Liminal,
            status: "desconhecido".into(),
            connected_places: vec![],
            affected_by: vec![],
            summary: Some("Lugar generico para eventos sem localizacao especifica.".into()),
            tags: vec!["placeholder".into()],
        };

        let saved = self.place_repo.create(place).await?;
        saved.id.ok_or_else(|| anyhow!("Place salvo sem ID"))
    }

    /// Acesso ao repo de chains para uso externo (ex: handlers).
    pub fn chain_repo_ref(&self) -> &ChainRepo {
        &self.chain_repo
    }

    /// Regenera choices para uma chain que nao as tem salvas.
    /// Chama o Gemini com apenas o texto da cena para produzir 3 choices e persiste no banco.
    pub async fn regenerate_choices(&self, chain_id_str: &str, scene_text: &str) -> Result<Vec<String>> {
        info!(chain_id = %chain_id_str, "[StoryService] Regenerando choices ausentes");
        let prompt = build_choices_regen_prompt(scene_text);
        let raw = self
            .gemini
            .generate(CHOICES_REGEN_SYSTEM_PROMPT, &prompt)
            .await
            .context("Gemini falhou ao regenerar choices")?;

        let clean = raw
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();

        let resp: ChoicesOnlyResponse = serde_json::from_str(clean)
            .map_err(|e| anyhow!("Falha ao parsear choices regeneradas: {e}\nRaw: {clean}"))?;

        if resp.choices.is_empty() {
            return Err(anyhow!("Gemini retornou choices vazias na regeneracao"));
        }

        // Persiste de volta no banco via UPDATE patch
        let thing = parse_thing(chain_id_str)?;
        self.chain_repo
            .db_ref()
            .query("UPDATE $id SET scene_choices = $choices, auto_choice = $auto_choice")
            .bind(("id", thing))
            .bind(("choices", resp.choices.clone()))
            .bind(("auto_choice", resp.auto_choice))
            .await
            .context("Falha ao salvar choices regeneradas no banco")?;

        info!(
            count = resp.choices.len(),
            "[StoryService] Choices regeneradas e salvas com sucesso"
        );
        Ok(resp.choices)
    }

    /// Lista todas as chains raiz (historias iniciadas), mais recente primeiro.
    pub async fn list_stories(&self) -> Result<Vec<StorySummary>> {
        let mut res = self
            .chain_repo
            .db_ref()
            .query("SELECT * FROM chain WHERE parent_chain = NONE ORDER BY id DESC")
            .await?;
        let chains: Vec<crate::models::narrative::chain::Chain> =
            res.take(0).unwrap_or_default();

        let items = chains
            .into_iter()
            .filter_map(|c| {
                let chain_id = c.id.as_ref()?.to_string();
                Some(StorySummary {
                    chain_id,
                    title: c.title.clone(),
                    summary: c.summary.clone(),
                    tags: c.tags.clone(),
                    has_prologue: c.prologue.is_some(),
                })
            })
            .collect();
        Ok(items)
    }

    /// Deleta uma historia inteira: encontra a raiz e exclui todas as chains da arvore.
    pub async fn delete_story(&self, chain_id_str: &str) -> Result<()> {
        // Sobe ate a raiz
        let root = self.find_root(chain_id_str).await?;

        // BFS: coleta todos os IDs da arvore
        let mut to_delete: Vec<Thing> = vec![root];
        let mut i = 0;
        while i < to_delete.len() {
            let current = to_delete[i].clone();
            let children = self.chain_repo.get_children(&current).await.unwrap_or_default();
            for child in children {
                if let Some(id) = child.id {
                    to_delete.push(id);
                }
            }
            i += 1;
        }

        // Deleta tudo
        for id in &to_delete {
            self.chain_repo.db_ref()
                .query("DELETE $id")
                .bind(("id", id.clone()))
                .await?;
        }

        info!(count = to_delete.len(), "[StoryService] Historia deletada");
        Ok(())
    }

    /// Sobe pelo parent_chain ate encontrar a raiz.
    async fn find_root(&self, chain_id_str: &str) -> Result<Thing> {
        let mut current = parse_thing(chain_id_str)?;
        loop {
            let chain = self
                .chain_repo
                .get(&current)
                .await?
                .ok_or_else(|| anyhow!("Chain nao encontrada ao buscar raiz: {current}"))?;
            match chain.parent_chain {
                Some(parent) => current = parent,
                None => return Ok(current),
            }
        }
    }

    /// Retorna as choices persistidas na chain ou vazio se nao encontrar.
    pub async fn get_cached_choices(&self, chain_id_str: &str) -> Result<Vec<String>> {
        let thing = parse_thing(chain_id_str)?;
        let chain = self
            .chain_repo
            .get(&thing)
            .await?
            .ok_or_else(|| anyhow!("Chain nao encontrada: {chain_id_str}"))?;
        Ok(chain.scene_choices)
    }

    async fn chain_depth(&self, chain_id: &Thing) -> Result<usize> {
        let mut depth = 0usize;
        let mut current = chain_id.clone();
        loop {
            let chain = match self.chain_repo.get(&current).await? {
                Some(c) => c,
                None => break,
            };
            match chain.parent_chain {
                Some(parent) => {
                    depth += 1;
                    current = parent;
                }
                None => break,
            }
        }
        Ok(depth)
    }
}

// ---------------------------------------------------------------------------
// Utilitarios de Thing <-> String
// ---------------------------------------------------------------------------

pub fn thing_to_string(thing: &Thing) -> String {
    format!("{}:{}", thing.tb, thing.id)
}

pub fn parse_thing(s: &str) -> Result<Thing> {
    let parts: Vec<&str> = s.splitn(2, ':').collect();
    if parts.len() != 2 {
        return Err(anyhow!("Formato de ID invalido: '{s}'. Esperado 'tabela:id'"));
    }
    Ok(Thing::from((parts[0], parts[1])))
}
