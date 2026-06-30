//! Analysis pipeline stages for debug logging

#[derive(Debug, Clone, Copy, serde::Serialize, PartialEq, Eq, Hash)]
pub enum AnalysisStage {
    Capture,
    PathResolution,
    FileDiscovery,
    CacheLookup,
    Parsing,
    Aggregation,
    AiSynopsis,
    AiCompletion,
    AiRelevance,
    HeuristicFallback,
    DbPersistence,
    FrontendRender,
    DebugMode,
    ReplayLoad,
    ReplayRun,
}

impl std::fmt::Display for AnalysisStage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AnalysisStage::Capture => write!(f, "capture"),
            AnalysisStage::PathResolution => write!(f, "path_resolution"),
            AnalysisStage::FileDiscovery => write!(f, "file_discovery"),
            AnalysisStage::CacheLookup => write!(f, "cache_lookup"),
            AnalysisStage::Parsing => write!(f, "parsing"),
            AnalysisStage::Aggregation => write!(f, "aggregation"),
            AnalysisStage::AiSynopsis => write!(f, "ai_synopsis"),
            AnalysisStage::AiCompletion => write!(f, "ai_completion"),
            AnalysisStage::AiRelevance => write!(f, "ai_relevance"),
            AnalysisStage::HeuristicFallback => write!(f, "heuristic_fallback"),
            AnalysisStage::DbPersistence => write!(f, "db_persistence"),
            AnalysisStage::FrontendRender => write!(f, "frontend_render"),
            AnalysisStage::DebugMode => write!(f, "debug_mode"),
            AnalysisStage::ReplayLoad => write!(f, "replay_load"),
            AnalysisStage::ReplayRun => write!(f, "replay_run"),
        }
    }
}

impl From<String> for AnalysisStage {
    fn from(s: String) -> Self {
        s.to_lowercase().as_str().into()
    }
}

impl From<&str> for AnalysisStage {
    fn from(s: &str) -> Self {
        s.to_lowercase().as_str().into()
    }
}

impl<'de> serde::Deserialize<'de> for AnalysisStage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(s.into())
    }
}
