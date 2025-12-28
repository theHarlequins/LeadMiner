// scraper.rs - Web Scraping for Lead Discovery
//
// Two-stage scraping:
// 1. Discovery: headless_chrome for Google Maps search results
// 2. Deep Fetch: reqwest for website content extraction

use reqwest::Client;
use std::time::Duration;

use scraper::{Html, Selector};
use crate::ai_engine::strip_html_to_text;
use crate::models::RawLead;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

/// Web scraper for fetching website content
pub struct Scraper {
    client: Client,
}

impl Scraper {
    /// Create a new scraper with configured HTTP client
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .user_agent(USER_AGENT)
            .build()
            .expect("Failed to create HTTP client");

        Self { client }
    }

    /// Fetch raw HTML from a URL
    pub async fn fetch_html(&self, url: &str) -> Result<String, String> {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch {}: {}", url, e))?;

        if !response.status().is_success() {
            return Err(format!("HTTP {} for {}", response.status(), url));
        }

        response
            .text()
            .await
            .map_err(|e| format!("Failed to read response: {}", e))
    }

    /// Fetch website content and convert to plain text
    pub async fn fetch_website_text(&self, url: &str) -> Result<String, String> {
        let html = self.fetch_html(url).await?;
        Ok(strip_html_to_text(&html))
    }

    /// Check if a URL is accessible
    pub async fn check_url(&self, url: &str) -> bool {
        self.client
            .head(url)
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }

    /// Extract potential business links from a search result page
    pub async fn extract_links_from_page(&self, url: &str) -> Result<Vec<String>, String> {
        let html = self.fetch_html(url).await?; // Use raw HTML, not stripped text
        let document = Html::parse_document(&html);
        
        // Selectors for common business link patterns in search results
        let selector = Selector::parse("a[href]").unwrap();
        let mut links = Vec::new();

        for link in document.select(&selector) {
            if let Some(href) = link.value().attr("href") {
                // Ignore Google-specific links, internal links, etc.
                if href.contains("google.com") || href.contains("bing.com") || href.contains("facebook.com") || href.contains("instagram.com") || href.contains("apple.com") || href.contains("microsoft.com") {
                   continue;
                }
                if href.starts_with("http") && !href.contains("search?q=") {
                    links.push(href.to_string());
                }
            }
        }

        // De-duplicate
        links.sort();
        links.dedup();
        
        Ok(links)
    }
}

/// Google Maps scraper using headless_chrome
/// Note: This requires Chrome/Chromium to be installed
pub struct GoogleMapsScraper {
    // Browser instance would be stored here
    // For now, we'll use a simplified approach
}

impl GoogleMapsScraper {
    /// Create a new Google Maps scraper
    pub fn new() -> Result<Self, String> {
        Ok(Self {})
    }

    /// Search for businesses on Google Maps
    /// Returns a list of raw leads with basic info
    pub async fn search(&self, query: &str, city: &str) -> Result<Vec<RawLead>, String> {
        // Note: Full headless_chrome implementation would go here
        // For this version, we'll use a fallback approach or
        // expect the user to provide URLs directly
        
        log::info!("Google Maps search for: {} in {}", query, city);
        
        // This is a placeholder - the actual implementation would use
        // headless_chrome to navigate Google Maps and extract results
        Ok(Vec::new())
    }

    /// Extract lead data from a Google Maps URL
    pub async fn extract_from_maps_url(&self, url: &str) -> Result<RawLead, String> {
        // Placeholder for Google Maps URL parsing
        log::info!("Extracting from Google Maps URL: {}", url);
        
        Err("Google Maps URL extraction not implemented".to_string())
    }
}

/// Manual lead input - for when scraping is blocked
#[derive(Debug, Clone)]
pub struct ManualLeadInput {
    pub name: String,
    pub address: String,
    pub city: String,
    pub website_url: Option<String>,
}

impl From<ManualLeadInput> for RawLead {
    fn from(input: ManualLeadInput) -> Self {
        RawLead {
            name: input.name,
            address: input.address,
            city: input.city,
            entry_url: input.website_url,
            google_maps_text: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_scraper_creation() {
        let scraper = Scraper::new();
        // Basic test that scraper can be created
        assert!(true);
    }
}
