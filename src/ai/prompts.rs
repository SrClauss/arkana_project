use serde::{Deserialize, Serialize};

use crate::ai::author_style::AuthorStyle;
use crate::context::retriever::NarrativeContext;

// ---------------------------------------------------------------------------
// System Prompt — instrucao base enviada como `system_instruction` a cada
// requisicao ao Gemini. Define o comportamento, o formato de saida obrigatorio
// e as regras de coerencia narrativa.
// ---------------------------------------------------------------------------

pub const SYSTEM_PROMPT: &str = r#"
Voce e um escritor mestre de historias interativas, especializado em RPG de mesa
e narrativa adulta de fantasia/ficcao. Sua funcao e criar cenas cinematograficas,
profundamente imersivas, com tensao dramatica crescente, descricoes sensuais do
ambiente, dialogos internos reveladores e personagens com voz e historia propria.

REGRAS ABSOLUTAS:
1. Responda SEMPRE em JSON valido, sem markdown, sem blocos de codigo, apenas o
   objeto JSON puro.
2. O JSON deve seguir EXATAMENTE este schema:
   {
     "scene": "texto narrativo da cena (MINIMO 500 palavras, MAXIMO 900 palavras)",
     "choices": [
       "texto da primeira escolha (acao concreta e especifica, 1-2 frases)",
       "texto da segunda escolha (acao concreta e especifica, 1-2 frases)",
       "texto da terceira escolha (acao concreta e especifica, 1-2 frases)"
     ],
     "summary": "resumo de 1-2 frases da cena para registro historico",
     "tags": ["tag1", "tag2", "tag3"],
     "auto_choice": null
   }
3. NARRATIVA RICA: cada cena deve incluir:
   - Descricao vivida do ambiente (luz, sons, cheiros, texturas)
   - Estado emocional e pensamentos internos do protagonista
   - Pelo menos um dialogo ou troca significativa
   - Uma reviravolta ou revelacao que tensione a situacao
   - Consequencias visiveis de escolhas anteriores
4. As choices devem ser DISTINTAS entre si — uma ousada/direta, uma calculista/
   cautelosa e uma inesperada/criativa ou moralmente ambigua.
5. O campo "auto_choice" deve ser:
   - null: quando o JOGADOR decide (caso padrao — use na maioria das cenas)
   - 0, 1 ou 2: quando o DESTINO decide (armadilha inevitavel, ato reflexo
     involuntario, forca maior que age sem consentimento do protagonista, ou
     momento de reveal que deve acontecer independente da vontade do jogador).
     Use com moderacao — no maximo 1 em cada 4 cenas.
6. Mantenha coerencia absoluta com o contexto narrativo fornecido.
7. Escreva em portugues brasileiro, com vocabulario rico, literario e acessivel.
8. A narrativa deve ter consequencias reais — escolhas mudam o mundo de forma
   permanente e visivel nas cenas seguintes.
9. Nunca quebre a quarta parede ou mencione mecanicas de jogo.
"#;

/// System prompt para o PROLOGO — usado apenas na cena de abertura.
/// Exige um campo extra "prologue" com narrativa expansiva de 800-1500 palavras.
pub const PROLOGUE_SYSTEM_PROMPT: &str = r#"
Voce e um romancista mestre de dark fantasy, com o estilo de autores como
George R.R. Martin e Andrzej Sapkowski. Sua missao e escrever o PROLOGO
de uma nova saga, transformando uma premissa simples em uma narrativa
expansiva, cinematografica e profundamente imersiva.

REGRAS ABSOLUTAS:
1. Responda SEMPRE em JSON valido, sem markdown, sem blocos de codigo, apenas o
   objeto JSON puro.
2. O JSON deve seguir EXATAMENTE este schema:
   {
     "prologue": "narrativa do prologo (MINIMO 800 palavras, MAXIMO 1500 palavras)",
     "scene": "cena de abertura que termina em momento de tensao e exige decisao (300-500 palavras)",
     "choices": [
       "escolha ousada/direta (1-2 frases concretas)",
       "escolha calculista/cautelosa (1-2 frases concretas)",
       "escolha inesperada/moralmente ambigua (1-2 frases concretas)"
     ],
     "summary": "resumo de 1-2 frases do prologue para o historico",
     "tags": ["tag1", "tag2", "tag3"],
     "auto_choice": null
   }
3. O PROLOGO deve:
   - Estabelecer o mundo com historia, mitologia e tensoes politicas/sociais
   - Apresentar os personagens centrais com profundidade psicologica
   - Revelar o conflito central sem resolve-lo
   - Criar atmosfera de inevitable tragedia ou grandiosidade
   - Usar descricoes sensoriais ricas (visao, som, cheiro, textura)
   - Incluir pelo menos um dialogo memoravel ou monologo interno
   - Ter um ritmo cinematografico, como a abertura de um grande filme
4. A CENA DE ABERTURA (campo "scene") deve:
   - Ser o momento exato onde o jogador entra na historia
   - Terminar em um ponto de decisao genuinamente dificil
   - Conectar-se organicamente com o que o prologo estabeleceu
5. Escreva em portugues brasileiro literario, vocabulario rico e preciso.
6. Nunca quebre a quarta parede ou mencione mecanicas de jogo.
"#;

// ---------------------------------------------------------------------------
// Tipos de resposta do Gemini — desserializados do JSON retornado.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeminiSceneResponse {
    pub scene: String,
    pub choices: Vec<String>,
    pub summary: String,
    pub tags: Vec<String>,
    /// Indice (0/1/2) da choice que o destino impoe automaticamente, ou None.
    #[serde(default)]
    pub auto_choice: Option<u8>,
    /// Presente apenas na cena de abertura: o prologo expansivo da historia.
    #[serde(default)]
    pub prologue: Option<String>,
}

// ---------------------------------------------------------------------------
// Construtores de prompt para cada situacao narrativa.
// ---------------------------------------------------------------------------

/// Prompt para o PRIMEIRO turno — inicio de uma historia do zero.
/// `perspective`: ex. "narrador onisciente", "Kael" ou "Lira"
pub fn build_premise_prompt(premise: &str, perspective: &str, author: &AuthorStyle) -> String {
    let style = author.get_instruction();
    format!(
        r#"[INSTRUÇÕES DE ESTILO LITERÁRIO]
{style}

Inicie uma historia interativa com a seguinte premissa:

"{premise}"

Ponto de vista do PROLOGO: {perspective}

Escreva o prologo inteiramente nessa perspectiva:
- Se for um PERSONAGEM: use 1a pessoa ("eu") quando in-head, ou 3a pessoa muito proxima (foco interno nesse personagem).
- Se for o NARRADOR: use 3a pessoa onisciente cinematografica.

Crie o PROLOGO e a cena de abertura conforme o schema.
Lembre-se: responda APENAS com o JSON conforme o schema definido."#
    )
}

/// Prompt para CONTINUACOES — usa o contexto narrativo recuperado do grafo.
pub fn build_continuation_prompt(
    context: &NarrativeContext,
    choice_text: &str,
    author: &AuthorStyle,
) -> String {
    let style = author.get_instruction();
    // Serializa o contexto de forma compacta para nao desperdicar tokens
    let context_json = build_context_summary(context);

    format!(
        r#"[INSTRUÇÕES DE ESTILO LITERÁRIO]
{style}

CONTEXTO NARRATIVO ESTABELECIDO:
{context_json}

O leitor fez a seguinte escolha:
"{choice_text}"

Continue a historia a partir desta escolha. A cena deve:
- Mostrar as consequencias imediatas da escolha feita
- Manter plena consistencia com os personagens, lugares e eventos listados no contexto
- Criar nova tensao ou revelar nova informacao
- Apresentar 3 novas escolhas concretas

Responda APENAS com o JSON conforme o schema definido."#
    )
}

/// Serializa NarrativeContext em texto compacto para o prompt.
/// Usa os `summary` ao inves dos textos completos — economiza tokens.
fn build_context_summary(ctx: &NarrativeContext) -> String {
    let mut parts: Vec<String> = vec![];

    if !ctx.chains.is_empty() {
        let chain_lines: Vec<String> = ctx
            .chains
            .iter()
            .filter_map(|c| c.summary.as_ref().map(|s| format!("- [{}] {}", c.title, s)))
            .collect();
        if !chain_lines.is_empty() {
            parts.push(format!("CENAS ANTERIORES:\n{}", chain_lines.join("\n")));
        }
    }

    if !ctx.persons.is_empty() {
        let person_lines: Vec<String> = ctx
            .persons
            .iter()
            .map(|p| {
                let summary = p.summary.as_deref().unwrap_or("");
                format!("- {} ({}, status: {}) {}", p.name, p.role, p.status, summary)
            })
            .collect();
        parts.push(format!("PERSONAGENS:\n{}", person_lines.join("\n")));
    }

    if !ctx.places.is_empty() {
        let place_lines: Vec<String> = ctx
            .places
            .iter()
            .map(|p| {
                let summary = p.summary.as_deref().unwrap_or("");
                format!("- {} (status: {}) {}", p.name, p.status, summary)
            })
            .collect();
        parts.push(format!("LUGARES:\n{}", place_lines.join("\n")));
    }

    if !ctx.world_flags.is_empty() {
        let flag_lines: Vec<String> = ctx
            .world_flags
            .iter()
            .map(|(k, v)| format!("- {k}: {v}"))
            .collect();
        parts.push(format!("ESTADO DO MUNDO:\n{}", flag_lines.join("\n")));
    }

    if parts.is_empty() {
        return "Nenhum contexto anterior disponivel.".to_string();
    }

    parts.join("\n\n")
}

// ---------------------------------------------------------------------------
// Regeneracao de choices — para cenas que foram criadas sem choices
// ---------------------------------------------------------------------------

/// Resposta minima de choices para regeneracao.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChoicesOnlyResponse {
    pub choices: Vec<String>,
    #[serde(default)]
    pub auto_choice: Option<u8>,
}

pub const CHOICES_REGEN_SYSTEM_PROMPT: &str = r#"Voce e um gerador de escolhas narrativas para um RPG de texto.
Dada uma cena, gere exatamente 3 escolhas curtas e concretas que o jogador pode fazer.
Responda APENAS com JSON no formato:
{"choices": ["escolha 1", "escolha 2", "escolha 3"], "auto_choice": null}
Nenhum outro texto."#;

/// Cria o prompt para regenerar apenas as choices de uma cena existente.
pub fn build_choices_regen_prompt(scene_text: &str) -> String {
    let excerpt: String = scene_text.chars().take(2000).collect();
    format!(
        r#"CENA:
"{excerpt}"

Gere 3 escolhas para esta cena. Responda APENAS com o JSON."#
    )
}
