use fi_core::{CompletionAssessment, FileAnalysisResult};
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelevanceScore {
    pub score: u8,
    pub reason: String,
    pub matched_keywords: Vec<String>,
}

#[async_trait::async_trait]
pub trait AiProvider: Send + Sync {
    async fn generate_synopsis(
        &self,
        items: &[FileAnalysisResult],
        metrics: &SynopsisMetrics,
    ) -> Result<String>;

    async fn assess_completion(
        &self,
        items: &[FileAnalysisResult],
        metrics: &SynopsisMetrics,
    ) -> Result<CompletionAssessment>;

    async fn score_relevance(
        &self,
        item: &FileAnalysisResult,
        goal: &str,
        context: Option<&str>,
    ) -> Result<RelevanceScore>;
}

#[derive(Debug)]
pub struct SynopsisMetrics {
    pub total_files: usize,
    pub code_files: usize,
    pub doc_files: usize,
    pub languages: Vec<String>,
    pub file_tree: String,
    pub content_samples: String,
}
