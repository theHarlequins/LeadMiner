// settings.rs - Application Settings Persistence
//
// Manages user configuration storage and retrieval:
// - OpenRouter API key
// - Model selection
// - Custom system prompts

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::fs;

use crate::prompts::DEFAULT_EXTRACTION_PROMPT;

const SETTINGS_FILE: &str = "settings.json";

/// Application settings structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub openrouter_api_key: String,
    pub model_id: String,
    pub system_prompt: String,
    pub auto_export_csv: bool,
    pub export_path: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            openrouter_api_key: String::new(),
            model_id: "google/gemini-2.0-flash-exp:free".to_string(),
            system_prompt: DEFAULT_EXTRACTION_PROMPT.to_string(),
            auto_export_csv: true,
            export_path: "leads_export.csv".to_string(),
        }
    }
}

/// Settings manager
pub struct SettingsManager {
    settings_path: PathBuf,
}

impl SettingsManager {
    /// Create a new settings manager for the given app directory
    pub fn new(app_dir: PathBuf) -> Self {
        Self {
            settings_path: app_dir.join(SETTINGS_FILE),
        }
    }

    /// Load settings from disk, or return defaults if not found
    pub fn load(&self) -> AppSettings {
        if !self.settings_path.exists() {
            return AppSettings::default();
        }

        match fs::read_to_string(&self.settings_path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
            Err(_) => AppSettings::default(),
        }
    }

    /// Save settings to disk
    pub fn save(&self, settings: &AppSettings) -> Result<(), String> {
        // Ensure parent directory exists
        if let Some(parent) = self.settings_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create settings directory: {}", e))?;
        }

        let content = serde_json::to_string_pretty(settings)
            .map_err(|e| format!("Failed to serialize settings: {}", e))?;

        fs::write(&self.settings_path, content)
            .map_err(|e| format!("Failed to write settings file: {}", e))?;

        Ok(())
    }

    /// Update only the API key
    pub fn update_api_key(&self, api_key: &str) -> Result<AppSettings, String> {
        let mut settings = self.load();
        settings.openrouter_api_key = api_key.to_string();
        self.save(&settings)?;
        Ok(settings)
    }

    /// Update only the model ID
    pub fn update_model(&self, model_id: &str) -> Result<AppSettings, String> {
        let mut settings = self.load();
        settings.model_id = model_id.to_string();
        self.save(&settings)?;
        Ok(settings)
    }

    /// Update the system prompt
    pub fn update_prompt(&self, prompt: &str) -> Result<AppSettings, String> {
        let mut settings = self.load();
        settings.system_prompt = prompt.to_string();
        self.save(&settings)?;
        Ok(settings)
    }

    /// Reset prompt to default
    pub fn reset_prompt_to_default(&self) -> Result<AppSettings, String> {
        let mut settings = self.load();
        settings.system_prompt = DEFAULT_EXTRACTION_PROMPT.to_string();
        self.save(&settings)?;
        Ok(settings)
    }
}
