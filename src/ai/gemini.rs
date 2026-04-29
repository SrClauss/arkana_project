use anyhow::{anyhow, Context, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info, warn};

/// Cliente HTTP para a API REST do Gemini.
pub struct GeminiClient {
    api_key: String,
    model: String,
    client: Client,
}

// ---------- Tipos de request ----------

#[derive(Serialize)]
struct GeminiRequest {
    system_instruction: SystemInstruction,
    contents: Vec<Content>,
    #[serde(rename = "generationConfig")]
    generation_config: GenerationConfig,
}

#[derive(Serialize)]
struct SystemInstruction {
    parts: Vec<Part>,
}

#[derive(Serialize, Deserialize)]
struct Content {
    role: String,
    parts: Vec<Part>,
}

#[derive(Serialize, Deserialize)]
struct Part {
    text: String,
}

#[derive(Serialize)]
struct GenerationConfig {
    temperature: f32,
    #[serde(rename = "maxOutputTokens")]
    max_output_tokens: u32,
    #[serde(rename = "responseMimeType")]
    response_mime_type: String,
}

// ---------- Tipos de response ----------

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Vec<Candidate>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Content,
    #[serde(rename = "finishReason", default)]
    finish_reason: String,
}

// ---------- Implementacao ----------

impl GeminiClient {
    pub fn new(api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            model: model.into(),
            client: Client::new(),
        }
    }

    /// Envia uma mensagem ao Gemini com um system prompt.
    /// Retorna o texto da resposta (esperamos JSON aqui).
    pub async fn generate(
        &self,
        system_prompt: &str,
        user_message: &str,
    ) -> Result<String> {
        self.generate_with_history(system_prompt, user_message, &[]).await
    }

    /// Envia mensagem com historico de conversa (para continuacoes).
    /// `history` e uma lista de pares (role: "user"|"model", texto).
    pub async fn generate_with_history(
        &self,
        system_prompt: &str,
        user_message: &str,
        history: &[(String, String)],
    ) -> Result<String> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        info!(
            model = %self.model,
            history_turns = history.len(),
            user_prompt_chars = user_message.len(),
            "[Gemini] Enviando requisicao"
        );
        debug!("[Gemini] user_prompt = {user_message}");

        let mut contents: Vec<Content> = history
            .iter()
            .map(|(role, text)| Content {
                role: role.clone(),
                parts: vec![Part { text: text.clone() }],
            })
            .collect();

        contents.push(Content {
            role: "user".into(),
            parts: vec![Part { text: user_message.to_string() }],
        });

        let body = GeminiRequest {
            system_instruction: SystemInstruction {
                parts: vec![Part { text: system_prompt.to_string() }],
            },
            contents,
            generation_config: GenerationConfig {
                temperature: 0.85,
                max_output_tokens: 65536,
                response_mime_type: "application/json".into(),
            },
        };

        let resp = self
            .client
            .post(&url)
            .json(&body)
            .send()
            .await
            .context("Falha na requisicao HTTP para o Gemini")?;

        let status = resp.status();
        info!(http_status = %status, "[Gemini] Resposta recebida");

        if !status.is_success() {
            let body_text = resp.text().await.unwrap_or_default();
            error!(
                http_status = %status,
                response_body = %body_text,
                "[Gemini] Erro HTTP da API"
            );
            return Err(anyhow!("Gemini retornou erro {status}: {body_text}"));
        }

        let raw_body = resp
            .text()
            .await
            .context("Falha ao ler corpo da resposta do Gemini")?;

        debug!("[Gemini] raw_response = {raw_body}");

        let parsed: GeminiResponse = serde_json::from_str(&raw_body)
            .with_context(|| format!("Falha ao desserializar envelope Gemini. Body: {raw_body}"))?;

        let text = parsed
            .candidates
            .into_iter()
            .next()
            .map(|c| {
                if c.finish_reason != "STOP" && !c.finish_reason.is_empty() {
                    warn!(
                        finish_reason = %c.finish_reason,
                        "[Gemini] Resposta nao terminou normalmente (possivel truncamento)"
                    );
                }
                c.content.parts.into_iter().next().map(|p| p.text)
            })
            .flatten()
            .ok_or_else(|| anyhow!("Gemini retornou candidatos vazios. Body: {raw_body}"))?;

        info!(response_chars = text.len(), "[Gemini] Texto extraido com sucesso");
        debug!("[Gemini] response_text = {text}");

        Ok(text)
    }
}
