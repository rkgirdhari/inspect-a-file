use crate::prompts::*;
use crate::provider::{AiProvider, RelevanceScore, SynopsisMetrics};
use anyhow::{anyhow, Result};
use fi_core::{CompletionAssessment, FileAnalysisResult, FileType};
use serde::Deserialize;
use serde_json::json;

pub struct OllamaProvider {
    base_url: String,
    model: String,
    temperature: f32,
    client: reqwest::Client,
}

impl OllamaProvider {
    pub fn new(base_url: impl Into<String>, model: impl Into<String>, temperature: f32) -> Self {
        Self {
            base_url: base_url.into(),
            model: model.into(),
            temperature,
            client: reqwest::Client::new(),
        }
    }

    async fn chat(&self, prompt: &str) -> Result<String> {
        let resp = self
            .client
            .post(format!("{}/api/generate", self.base_url))
            .json(&json!({
                "model": self.model,
                "prompt": prompt,
                "stream": false,
                "options": {
                    "temperature": self.temperature,
                    "num_predict": 500,
                }
            }))
            .send()
            .await?;

        if !resp.status().is_success() {
            return Err(anyhow!("Ollama returned {}", resp.status()));
        }

        #[derive(Deserialize)]
        struct OllamaResponse {
            response: String,
        }

        let data: OllamaResponse = resp.json().await?;
        Ok(data.response)
    }
}

#[async_trait::async_trait]
impl AiProvider for OllamaProvider {
    async fn generate_synopsis(
        &self,
        _items: &[FileAnalysisResult],
        metrics: &SynopsisMetrics,
    ) -> Result<String> {
        let prompt = SYNOPSIS_PROMPT
            .replace("{FILE_TREE}", &metrics.file_tree)
            .replace("{CONTENT_SAMPLES}", &metrics.content_samples)
            .replace("{TOTAL_FILES}", &metrics.total_files.to_string())
            .replace("{CODE_FILES}", &metrics.code_files.to_string())
            .replace("{DOC_FILES}", &metrics.doc_files.to_string())
            .replace("{LANGUAGES}", &metrics.languages.join(", "));

        self.chat(&prompt).await
    }

    async fn assess_completion(
        &self,
        items: &[FileAnalysisResult],
        metrics: &SynopsisMetrics,
    ) -> Result<CompletionAssessment> {
        let test_files = items
            .iter()
            .filter(|i| i.has_tests == Some(true))
            .count();
        let config_files = items
            .iter()
            .filter(|i| i.file_type == FileType::Config)
            .count();
        let todo_count: u32 = items.iter().filter_map(|i| i.todo_count).sum();
        let error_count: u32 = items.iter().filter_map(|i| i.error_count).sum();

        let prompt = COMPLETION_PROMPT
            .replace("{FILE_TREE}", &metrics.file_tree)
            .replace("{TOTAL_FILES}", &metrics.total_files.to_string())
            .replace("{CODE_FILES}", &metrics.code_files.to_string())
            .replace("{TEST_FILES}", &test_files.to_string())
            .replace("{DOC_FILES}", &metrics.doc_files.to_string())
            .replace("{CONFIG_FILES}", &config_files.to_string())
            .replace("{TODO_COUNT}", &todo_count.to_string())
            .replace("{ERROR_COUNT}", &error_count.to_string());

        let response = self.chat(&prompt).await?;
        let parsed: CompletionAssessment = serde_json::from_str(&extract_json(&response))
            .map_err(|e| anyhow!("Failed to parse completion JSON: {e} | raw: {response}"))?;
        Ok(parsed)
    }

    async fn score_relevance(
        &self,
        item: &FileAnalysisResult,
        goal: &str,
        context: Option<&str>,
    ) -> Result<RelevanceScore> {
        let prompt = RELEVANCE_PROMPT
            .replace("{GOAL}", goal)
            .replace("{CONTEXT}", context.unwrap_or("None provided"))
            .replace("{PATH}", &item.path)
            .replace("{TYPE}", &format!("{:?}", item.file_type))
            .replace("{SUMMARY}", item.summary.as_deref().unwrap_or("No summary"));

        let response = self.chat(&prompt).await?;
        let parsed: RelevanceScore = serde_json::from_str(&extract_json(&response))
            .map_err(|e| anyhow!("Failed to parse relevance JSON: {e} | raw: {response}"))?;
        Ok(parsed)
    }
}

/// Extract the first JSON object from a text blob (handles markdown fences).
pub fn extract_json(text: &str) -> String {
    let trimmed = text.trim();
    if let Some(start) = trimmed.find('{') {
        if let Some(end) = trimmed.rfind('}') {
            return trimmed[start..=end].to_string();
        }
    }
    trimmed.to_string()
}
