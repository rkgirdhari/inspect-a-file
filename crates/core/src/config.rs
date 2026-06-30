use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct AppConfig {
    pub hotkey: HotkeyConfig,
    pub ai: AiConfig,
    pub database: DbConfig,
    pub ui: UiConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            hotkey: HotkeyConfig::default(),
            ai: AiConfig::default(),
            database: DbConfig::default(),
            ui: UiConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct HotkeyConfig {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub mouse_button: MouseButton,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            ctrl: true,
            shift: true,
            alt: false,
            mouse_button: MouseButton::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct AiConfig {
    pub provider: AiProvider,
    pub ollama_base_url: String,
    pub ollama_model: String,
    pub openai_api_key: Option<String>,
    pub openai_model: String,
    pub temperature: f32,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            provider: AiProvider::Ollama,
            ollama_base_url: "http://localhost:11434".into(),
            ollama_model: "llama3.1:8b".into(),
            openai_api_key: None,
            openai_model: "gpt-4o-mini".into(),
            temperature: 0.3,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum AiProvider {
    Ollama,
    OpenAi,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct DbConfig {
    pub path: String,
}

impl Default for DbConfig {
    fn default() -> Self {
        let mut data_dir = dirs::data_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
        data_dir.push("file-inspector");
        data_dir.push("inspector.db");
        Self {
            path: data_dir.to_string_lossy().into_owned(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct UiConfig {
    pub overlay_color: String,
    pub overlay_opacity: f32,
    pub panel_width: u32,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            overlay_color: "#3b82f6".into(),
            overlay_opacity: 0.25,
            panel_width: 420,
        }
    }
}
