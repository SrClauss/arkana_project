use anyhow::Result;
use async_trait::async_trait;

/// Provedor de embeddings. Implemente esta trait para conectar
/// qualquer backend (OpenAI, Ollama, candle, etc.) sem alterar
/// o restante do sistema.
#[async_trait]
pub trait EmbeddingProvider: Send + Sync {
    /// Retorna o vetor semantico do texto fornecido.
    async fn embed(&self, text: &str) -> Result<Vec<f32>>;

    /// Dimensao dos vetores gerados. Deve coincidir com o MTREE do schema.
    fn dimension(&self) -> usize;
}

// ------------------------------------------------------------------
// Implementacao noop (desenvolvimento / testes sem API externa)
// ------------------------------------------------------------------

/// EmbeddingProvider que retorna vetores zerados.
/// Substitua por uma implementacao real antes de usar busca semantica.
pub struct NoopEmbedding {
    pub dim: usize,
}

impl NoopEmbedding {
    pub fn new(dim: usize) -> Self {
        Self { dim }
    }
}

#[async_trait]
impl EmbeddingProvider for NoopEmbedding {
    async fn embed(&self, _text: &str) -> Result<Vec<f32>> {
        Ok(vec![0.0_f32; self.dim])
    }

    fn dimension(&self) -> usize {
        self.dim
    }
}

// ------------------------------------------------------------------
// Placeholder para OpenAI (esqueleto pronto para preencher)
// ------------------------------------------------------------------

/// Conecta na API da OpenAI para gerar embeddings (text-embedding-ada-002).
/// Requer a crate `reqwest` e variavel de ambiente `OPENAI_API_KEY`.
pub struct OpenAiEmbedding {
    pub model: String,
}

impl OpenAiEmbedding {
    pub fn new(model: impl Into<String>) -> Self {
        Self { model: model.into() }
    }
}

#[async_trait]
impl EmbeddingProvider for OpenAiEmbedding {
    async fn embed(&self, _text: &str) -> Result<Vec<f32>> {
        // TODO: implementar chamada HTTP para https://api.openai.com/v1/embeddings
        // Exemplo de request body:
        // {"model": self.model, "input": text}
        // O vetor esta em response.data[0].embedding
        anyhow::bail!("OpenAiEmbedding ainda nao implementado. Use NoopEmbedding durante desenvolvimento.")
    }

    fn dimension(&self) -> usize {
        1536 // dimensao padrao de text-embedding-ada-002
    }
}
