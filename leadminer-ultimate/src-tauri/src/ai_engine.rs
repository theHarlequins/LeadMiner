// ai_engine.rs - OpenRouter AI Integration for Lead Enrichment
//
// This module handles all AI-related operations:
// - Fetching available models from OpenRouter
// - Analyzing leads with LLM to extract structured data
// - HTML to text conversion for token optimization

use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::models::{AiExtractionResponse, EnrichedLead, OpenRouterModel, RawLead};
use crate::prompts::{DEFAULT_EXTRACTION_PROMPT, USER_PROMPT_TEMPLATE, GOOGLE_MAPS_PROMPT};

const OPENROUTER_API_URL: &str = "https://openrouter.ai/api/v1/chat/completions";
const OPENROUTER_MODELS_URL: &str = "https://openrouter.ai/api/v1/models";
const MAX_TEXT_LENGTH: usize = 15000; // Truncate to save tokens

/// AI Engine - handles all interactions with OpenRouter API
#[derive(Clone)]
pub struct AiEngine {
    client: Client,
    settings: Arc<RwLock<AiSettings>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AiSettings {
    pub api_key: String,
    pub model_id: String,
    pub system_prompt: String,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            model_id: "google/gemini-2.0-flash-exp:free".to_string(),
            system_prompt: DEFAULT_EXTRACTION_PROMPT.to_string(),
        }
    }
}

/// OpenRouter API Request/Response structures
#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    response_format: Option<ResponseFormat>,
}

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ResponseFormat {
    #[serde(rename = "type")]
    format_type: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Debug, Deserialize)]
struct Choice {
    message: MessageContent,
}

#[derive(Debug, Deserialize)]
struct MessageContent {
    content: String,
}

/// Models response from OpenRouter
#[derive(Debug, Deserialize)]
struct ModelsResponse {
    data: Vec<ModelData>,
}

#[derive(Debug, Deserialize)]
struct ModelData {
    id: String,
    name: String,
    pricing: PricingData,
}

#[derive(Debug, Deserialize)]
struct PricingData {
    prompt: String,
    completion: String,
}

impl AiEngine {
    /// Create a new AI Engine instance
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            settings: Arc::new(RwLock::new(AiSettings::default())),
        }
    }

    /// Update AI settings
    pub async fn update_settings(&self, settings: AiSettings) {
        let mut current = self.settings.write().await;
        *current = settings;
    }

    /// Get current settings
    pub async fn get_settings(&self) -> AiSettings {
        self.settings.read().await.clone()
    }

    /// Fetch available models from OpenRouter
    pub async fn fetch_models(&self, api_key: &str) -> Result<Vec<OpenRouterModel>, String> {
        let response = self
            .client
            .get(OPENROUTER_MODELS_URL)
            .header("Authorization", format!("Bearer {}", api_key))
            .header("HTTP-Referer", "https://leadminer.app")
            .header("X-Title", "LeadMiner")
            .send()
            .await
            .map_err(|e| format!("Failed to fetch models: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("API error {}: {}", status, text));
        }

        let models_response: ModelsResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse models response: {}", e))?;

        Ok(models_response
            .data
            .into_iter()
            .map(|m| OpenRouterModel {
                id: m.id,
                name: m.name,
                pricing: crate::models::ModelPricing {
                    prompt: m.pricing.prompt,
                    completion: m.pricing.completion,
                },
            })
            .collect())
    }

    /// Analyze a lead with AI to extract structured data
    pub async fn analyze_lead_with_ai(
        &self,
        raw_lead: &RawLead,
        raw_text: Option<&str>,
    ) -> Result<EnrichedLead, String> {
        let settings = self.settings.read().await;
        
        if settings.api_key.is_empty() {
            return Err("API key not configured".to_string());
        }

        // Determine which prompt and text to use
        let (system_prompt, user_text) = if let Some(text) = raw_text {
            let truncated = truncate_text(text, MAX_TEXT_LENGTH);
            let user_prompt = USER_PROMPT_TEMPLATE.replace("{website_text}", &truncated);
            (settings.system_prompt.clone(), user_prompt)
        } else if let Some(ref maps_text) = raw_lead.google_maps_text {
            let user_prompt = USER_PROMPT_TEMPLATE.replace("{website_text}", maps_text);
            (GOOGLE_MAPS_PROMPT.to_string(), user_prompt)
        } else {
            return Err("No text available for analysis".to_string());
        };

        // Build the request
        let request = ChatRequest {
            model: settings.model_id.clone(),
            messages: vec![
                ChatMessage {
                    role: "system".to_string(),
                    content: system_prompt,
                },
                ChatMessage {
                    role: "user".to_string(),
                    content: user_text,
                },
            ],
            response_format: Some(ResponseFormat {
                format_type: "json_object".to_string(),
            }),
        };

        // Call OpenRouter API
        let response = self
            .client
            .post(OPENROUTER_API_URL)
            .header("Authorization", format!("Bearer {}", settings.api_key))
            .header("HTTP-Referer", "https://leadminer.app")
            .header("X-Title", "LeadMiner")
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| format!("API request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("API error {}: {}", status, text));
        }

        let chat_response: ChatResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse API response: {}", e))?;

        // Parse the AI response
        let content = chat_response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .ok_or_else(|| "No response from AI".to_string())?;

        // Try to parse JSON from the response
        let ai_data: AiExtractionResponse = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse AI JSON: {} - Raw: {}", e, content))?;

        // Build the enriched lead
        Ok(EnrichedLead {
            id: 0, // Will be set by database
            name: raw_lead.name.clone(),
            address: raw_lead.address.clone(),
            city: raw_lead.city.clone(),
            phones: ai_data.phones.unwrap_or_default(),
            emails: ai_data.emails.unwrap_or_default(),
            website_url: raw_lead.entry_url.clone(),
            instagram_url: ai_data.instagram_url,
            facebook_url: ai_data.facebook_url,
            tiktok_url: ai_data.tiktok_url,
            business_type: ai_data.business_type.unwrap_or_else(|| "Unknown".to_string()),
            price_segment: ai_data.price_segment.unwrap_or_else(|| "Unknown".to_string()),
            main_categories: ai_data.main_categories.unwrap_or_default(),
            sells_winter_shoes: ai_data.sells_winter_shoes.unwrap_or(false),
            vibe_description: ai_data.vibe_description.unwrap_or_default(),
            owner_name: ai_data.owner_name,
            risk_factor: ai_data.risk_factor.unwrap_or_else(|| "Unknown".to_string()),
            status: "New".to_string(),
            ai_failed: false,
            created_at: chrono::Utc::now().to_rfc3339(),
        })
    }
}

/// Strip HTML tags and convert to plain text
pub fn strip_html_to_text(html: &str) -> String {
    use scraper::{Html, Selector};

    let document = Html::parse_document(html);
    
    // Remove script and style elements
    let mut text = String::new();
    
    // Simple approach: extract all text nodes
    for node in document.root_element().descendants() {
        if let Some(text_node) = node.value().as_text() {
            let t = text_node.text.trim();
            if !t.is_empty() {
                text.push_str(t);
                text.push(' ');
            }
        }
    }

    // Clean up whitespace
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Truncate text to a maximum length, trying to break at word boundaries
fn truncate_text(text: &str, max_len: usize) -> String {
    if text.len() <= max_len {
        return text.to_string();
    }

    // Try to break at a space
    if let Some(pos) = text[..max_len].rfind(' ') {
        return text[..pos].to_string();
    }

    text[..max_len].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_html() {
        let html = r#"<html><body><h1>Title</h1><p>Paragraph</p></body></html>"#;
        let text = strip_html_to_text(html);
        assert!(text.contains("Title"));
        assert!(text.contains("Paragraph"));
    }

    #[test]
    fn test_truncate_text() {
        let text = "Hello world this is a test";
        assert_eq!(truncate_text(text, 100), text);
        assert_eq!(truncate_text(text, 11), "Hello world");
    }
}
