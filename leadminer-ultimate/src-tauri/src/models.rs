// models.rs - The "Maximum Data" Schema for Lead Intelligence
//
// This module defines the core data structures for deep lead profiling.
// Unlike traditional scrapers, we store AI-inferred business intelligence.

use serde::{Deserialize, Serialize};

/// Represents a raw lead discovered from Google Maps or other sources.
/// This is the initial state before AI enrichment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawLead {
    pub name: String,
    pub address: String,
    pub city: String,
    pub entry_url: Option<String>,
    pub google_maps_text: Option<String>,
}

/// The fully enriched lead with AI-extracted and inferred data.
/// This is the "brain" of our CRM - maximum structured data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnrichedLead {
    // Basic Info
    pub id: i64,
    pub name: String,
    pub address: String,
    pub city: String,

    // Contact Info (AI extracted & Normalized)
    /// Phone numbers normalized to Ukrainian format: ["380671234567"]
    pub phones: Vec<String>,
    /// Email addresses found on the website
    pub emails: Vec<String>,

    // Web Presence (Crucial for Sales)
    pub website_url: Option<String>,
    pub instagram_url: Option<String>,
    pub facebook_url: Option<String>,
    pub tiktok_url: Option<String>,

    // Business Intelligence (AI Inferred)
    /// e.g., "Showroom", "Chain Store", "Market Stall", "Boutique", "Online Only"
    pub business_type: String,
    /// "Low", "Mid", "Premium", "Luxury"
    pub price_segment: String,
    /// e.g., ["Women's Shoes", "Bags", "Accessories"]
    pub main_categories: Vec<String>,
    /// True if keywords like "Boots", "Fur", "Winter", "Угги" are found
    pub sells_winter_shoes: bool,

    // Qualitative Data
    /// AI summary: "Modern minimalist store, youth-oriented."
    pub vibe_description: String,
    /// Owner name if found in "About Us"
    pub owner_name: Option<String>,
    /// "Low" (Active site) / "High" (Abandoned/broken site)
    pub risk_factor: String,
    /// CRM status: "New", "Contacted", "Interested", "Not Interested", "Sold"
    pub status: String,
    /// True if AI failed to parse the response
    pub ai_failed: bool,
    /// ISO timestamp of creation
    pub created_at: String,
}

impl Default for EnrichedLead {
    fn default() -> Self {
        Self {
            id: 0,
            name: String::new(),
            address: String::new(),
            city: String::new(),
            phones: Vec::new(),
            emails: Vec::new(),
            website_url: None,
            instagram_url: None,
            facebook_url: None,
            tiktok_url: None,
            business_type: "Unknown".to_string(),
            price_segment: "Unknown".to_string(),
            main_categories: Vec::new(),
            sells_winter_shoes: false,
            vibe_description: String::new(),
            owner_name: None,
            risk_factor: "Unknown".to_string(),
            status: "New".to_string(),
            ai_failed: false,
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }
}

/// Database row representation (SQLite doesn't support arrays)
/// Arrays are stored as JSON strings
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LeadRow {
    pub id: i64,
    pub name: String,
    pub address: String,
    pub city: String,
    pub phones: String,        // JSON array
    pub emails: String,        // JSON array
    pub website_url: Option<String>,
    pub instagram_url: Option<String>,
    pub facebook_url: Option<String>,
    pub tiktok_url: Option<String>,
    pub business_type: String,
    pub price_segment: String,
    pub main_categories: String, // JSON array
    pub sells_winter_shoes: bool,
    pub vibe_description: String,
    pub owner_name: Option<String>,
    pub risk_factor: String,
    pub status: String,
    pub ai_failed: bool,
    pub created_at: String,
}

impl From<EnrichedLead> for LeadRow {
    fn from(lead: EnrichedLead) -> Self {
        Self {
            id: lead.id,
            name: lead.name,
            address: lead.address,
            city: lead.city,
            phones: serde_json::to_string(&lead.phones).unwrap_or_default(),
            emails: serde_json::to_string(&lead.emails).unwrap_or_default(),
            website_url: lead.website_url,
            instagram_url: lead.instagram_url,
            facebook_url: lead.facebook_url,
            tiktok_url: lead.tiktok_url,
            business_type: lead.business_type,
            price_segment: lead.price_segment,
            main_categories: serde_json::to_string(&lead.main_categories).unwrap_or_default(),
            sells_winter_shoes: lead.sells_winter_shoes,
            vibe_description: lead.vibe_description,
            owner_name: lead.owner_name,
            risk_factor: lead.risk_factor,
            status: lead.status,
            ai_failed: lead.ai_failed,
            created_at: lead.created_at,
        }
    }
}

impl From<LeadRow> for EnrichedLead {
    fn from(row: LeadRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            address: row.address,
            city: row.city,
            phones: serde_json::from_str(&row.phones).unwrap_or_default(),
            emails: serde_json::from_str(&row.emails).unwrap_or_default(),
            website_url: row.website_url,
            instagram_url: row.instagram_url,
            facebook_url: row.facebook_url,
            tiktok_url: row.tiktok_url,
            business_type: row.business_type,
            price_segment: row.price_segment,
            main_categories: serde_json::from_str(&row.main_categories).unwrap_or_default(),
            sells_winter_shoes: row.sells_winter_shoes,
            vibe_description: row.vibe_description,
            owner_name: row.owner_name,
            risk_factor: row.risk_factor,
            status: row.status,
            ai_failed: row.ai_failed,
            created_at: row.created_at,
        }
    }
}

/// AI extraction response schema - what we expect from the LLM
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiExtractionResponse {
    pub phones: Option<Vec<String>>,
    pub emails: Option<Vec<String>>,
    pub instagram_url: Option<String>,
    pub facebook_url: Option<String>,
    pub tiktok_url: Option<String>,
    pub business_type: Option<String>,
    pub price_segment: Option<String>,
    pub main_categories: Option<Vec<String>>,
    pub sells_winter_shoes: Option<bool>,
    pub vibe_description: Option<String>,
    pub owner_name: Option<String>,
    pub risk_factor: Option<String>,
}

/// Available models from OpenRouter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenRouterModel {
    pub id: String,
    pub name: String,
    pub pricing: ModelPricing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPricing {
    pub prompt: String,
    pub completion: String,
}

impl OpenRouterModel {
    pub fn is_free(&self) -> bool {
        self.pricing.prompt == "0" && self.pricing.completion == "0"
    }
}
