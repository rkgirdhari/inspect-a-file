mod provider;
mod ollama;
mod prompts;

pub use provider::{AiProvider, RelevanceScore, SynopsisMetrics};
pub use ollama::OllamaProvider;
