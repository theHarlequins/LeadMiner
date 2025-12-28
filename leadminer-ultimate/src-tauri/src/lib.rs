// lib.rs - Main Tauri Application Entry Point
//
// This file integrates all modules and exposes Tauri commands
// for the React frontend to call.

// Module declarations
mod ai_engine;
mod database;
mod models;
mod prompts;
mod scraper;
mod settings;

use std::sync::Arc;
use tokio::sync::Mutex;
use tauri::State;
use tauri::Manager;

// Re-exports for easier access
pub use ai_engine::{AiEngine, AiSettings};
pub use database::Database;
pub use models::{EnrichedLead, OpenRouterModel, RawLead};
pub use scraper::Scraper;
pub use settings::{AppSettings, SettingsManager};

/// Application state shared across all Tauri commands
pub struct AppState {
    pub ai_engine: AiEngine,
    pub database: Arc<Mutex<Option<Database>>>,
    pub scraper: Scraper,
    pub settings_manager: Arc<Mutex<Option<SettingsManager>>>,
}

// ============================================================================
// Tauri Commands - Settings
// ============================================================================

/// Load application settings
#[tauri::command]
async fn load_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let manager = state.settings_manager.lock().await;
    if let Some(ref mgr) = *manager {
        Ok(mgr.load())
    } else {
        Ok(AppSettings::default())
    }
}

/// Save application settings
#[tauri::command]
async fn save_settings(
    settings: AppSettings,
    state: State<'_, AppState>,
) -> Result<(), String> {
    // Save to disk
    let manager = state.settings_manager.lock().await;
    if let Some(ref mgr) = *manager {
        mgr.save(&settings)?;
    }

    // Update AI engine
    state.ai_engine.update_settings(AiSettings {
        api_key: settings.openrouter_api_key.clone(),
        model_id: settings.model_id.clone(),
        system_prompt: settings.system_prompt.clone(),
    }).await;

    Ok(())
}

/// Reset system prompt to default
#[tauri::command]
async fn reset_prompt(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let manager = state.settings_manager.lock().await;
    if let Some(ref mgr) = *manager {
        mgr.reset_prompt_to_default()
    } else {
        Ok(AppSettings::default())
    }
}

// ============================================================================
// Tauri Commands - AI Models
// ============================================================================

/// Fetch available models from OpenRouter
#[tauri::command]
async fn fetch_models(
    api_key: String,
    state: State<'_, AppState>,
) -> Result<Vec<OpenRouterModel>, String> {
    state.ai_engine.fetch_models(&api_key).await
}

// ============================================================================
// Tauri Commands - Lead Operations
// ============================================================================

/// Get all leads from database
#[tauri::command]
async fn get_leads(state: State<'_, AppState>) -> Result<Vec<EnrichedLead>, String> {
    let db = state.database.lock().await;
    if let Some(ref database) = *db {
        database.get_all_leads().await
    } else {
        Err("Database not initialized".to_string())
    }
}

/// Get leads filtered by city
#[tauri::command]
async fn get_leads_by_city(
    city: String,
    state: State<'_, AppState>,
) -> Result<Vec<EnrichedLead>, String> {
    let db = state.database.lock().await;
    if let Some(ref database) = *db {
        database.get_leads_by_city(&city).await
    } else {
        Err("Database not initialized".to_string())
    }
}

/// Delete a lead by ID
#[tauri::command]
async fn delete_lead(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.database.lock().await;
    if let Some(ref database) = *db {
        database.delete_lead(id).await
    } else {
        Err("Database not initialized".to_string())
    }
}

/// Update an existing lead
#[tauri::command]
async fn update_lead(lead: EnrichedLead, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.database.lock().await;
    if let Some(ref database) = *db {
        database.update_lead(&lead).await
    } else {
        Err("Database not initialized".to_string())
    }
}

/// Update only the status of a lead
#[tauri::command]
async fn update_lead_status(id: i64, status: String, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.database.lock().await;
    if let Some(ref database) = *db {
        let mut leads = database.get_all_leads().await?;
        if let Some(mut lead) = leads.into_iter().find(|l| l.id == id) {
            lead.status = status;
            database.update_lead(&lead).await
        } else {
            Err("Lead not found".to_string())
        }
    } else {
        Err("Database not initialized".to_string())
    }
}

/// Export leads to CSV
#[tauri::command]
async fn export_leads_csv(
    path: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = state.database.lock().await;
    if let Some(ref database) = *db {
        database.export_to_csv(&path).await
    } else {
        Err("Database not initialized".to_string())
    }
}

/// Get lead count
#[tauri::command]
async fn get_lead_count(state: State<'_, AppState>) -> Result<i64, String> {
    let db = state.database.lock().await;
    if let Some(ref database) = *db {
        database.get_lead_count().await
    } else {
        Ok(0)
    }
}

// ============================================================================
// Tauri Commands - Lead Analysis
// ============================================================================

/// Analyze a single lead with AI
#[tauri::command]
async fn analyze_lead(
    name: String,
    address: String,
    city: String,
    website_url: Option<String>,
    state: State<'_, AppState>,
) -> Result<EnrichedLead, String> {
    let raw_lead = RawLead {
        name,
        address,
        city,
        entry_url: website_url.clone(),
        google_maps_text: None,
    };

    // Fetch website content if URL provided
    let website_text = if let Some(ref url) = website_url {
        match state.scraper.fetch_website_text(url).await {
            Ok(text) => Some(text),
            Err(e) => {
                log::warn!("Failed to fetch website: {}", e);
                None
            }
        }
    } else {
        None
    };

    // Analyze with AI
    let mut enriched = state
        .ai_engine
        .analyze_lead_with_ai(&raw_lead, website_text.as_deref())
        .await
        .map_err(|e| {
            log::error!("AI analysis failed: {}", e);
            // Return a basic lead on failure
            e
        })?;

    // Save to database
    let db = state.database.lock().await;
    if let Some(ref database) = *db {
        let id = database.save_lead(&enriched).await?;
        enriched.id = id;
    }

    Ok(enriched)
}

/// Extract business links from a search result page
#[tauri::command]
async fn extract_links(url: String, state: State<'_, AppState>) -> Result<Vec<String>, String> {
    state.scraper.extract_links_from_page(&url).await
}

/// Analyze multiple leads in parallel
#[tauri::command]
async fn analyze_leads_batch(
    leads: Vec<RawLead>,
    state: State<'_, AppState>,
) -> Result<Vec<EnrichedLead>, String> {
    use futures::future::join_all;
    
    let ai_engine = state.ai_engine.clone();
    let scraper = Scraper::new();

    // Process leads in parallel
    let handles: Vec<_> = leads
        .into_iter()
        .map(|lead| {
            let engine = ai_engine.clone();
            let scraper = Scraper::new();
            
            async move {
                // Fetch website if available
                let website_text = if let Some(ref url) = lead.entry_url {
                    scraper.fetch_website_text(url).await.ok()
                } else {
                    None
                };

                // Analyze with AI
                match engine.analyze_lead_with_ai(&lead, website_text.as_deref()).await {
                    Ok(enriched) => Ok(enriched),
                    Err(e) => {
                        // Return a basic lead with ai_failed flag
                        Ok(EnrichedLead {
                            name: lead.name,
                            address: lead.address,
                            city: lead.city,
                            website_url: lead.entry_url,
                            ai_failed: true,
                            ..Default::default()
                        })
                    }
                }
            }
        })
        .collect();

    let results: Vec<Result<EnrichedLead, String>> = join_all(handles).await;

    // Save all successful results to database
    let db = state.database.lock().await;
    let mut saved_leads = Vec::new();

    for result in results {
        if let Ok(mut lead) = result {
            if let Some(ref database) = *db {
                if let Ok(id) = database.save_lead(&lead).await {
                    lead.id = id;
                }
            }
            saved_leads.push(lead);
        }
    }

    Ok(saved_leads)
}

/// Manually add a lead (without URL fetching)
#[tauri::command]
async fn add_manual_lead(
    lead: EnrichedLead,
    state: State<'_, AppState>,
) -> Result<EnrichedLead, String> {
    let db = state.database.lock().await;
    if let Some(ref database) = *db {
        let mut new_lead = lead.clone();
        let id = database.save_lead(&lead).await?;
        new_lead.id = id;
        Ok(new_lead)
    } else {
        Err("Database not initialized".to_string())
    }
}

// ============================================================================
// Application Entry Point
// ============================================================================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logging
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_handle = app.handle();
            
            // Get app data directory
            let app_dir = app_handle
                .path()
                .app_data_dir()
                .expect("Failed to get app data dir");

            // Create directory if it doesn't exist
            std::fs::create_dir_all(&app_dir).ok();

            // Initialize settings manager
            let settings_manager = SettingsManager::new(app_dir.clone());
            let settings = settings_manager.load();

            // Initialize AI engine with saved settings
            let ai_engine = AiEngine::new();
            
            // Initialize scraper
            let scraper = Scraper::new();

            // Create app state
            let app_state = AppState {
                ai_engine,
                database: Arc::new(Mutex::new(None)),
                scraper,
                settings_manager: Arc::new(Mutex::new(Some(settings_manager))),
            };

            // Store state
            app.manage(app_state);

            // Initialize database asynchronously
            let app_handle = app.handle().clone();
            let app_dir_clone = app_dir.clone();
            
            tauri::async_runtime::spawn(async move {
                match Database::new(app_dir_clone).await {
                    Ok(db) => {
                        let state: State<'_, AppState> = app_handle.state();
                        let mut database = state.database.lock().await;
                        *database = Some(db);
                        log::info!("Database initialized successfully");
                    }
                    Err(e) => {
                        log::error!("Failed to initialize database: {}", e);
                    }
                }

                // Load settings into AI engine
                let state: State<'_, AppState> = app_handle.state();
                let manager = state.settings_manager.lock().await;
                if let Some(ref mgr) = *manager {
                    let settings = mgr.load();
                    state.ai_engine.update_settings(AiSettings {
                        api_key: settings.openrouter_api_key,
                        model_id: settings.model_id,
                        system_prompt: settings.system_prompt,
                    }).await;
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Settings
            load_settings,
            save_settings,
            reset_prompt,
            // AI Models
            fetch_models,
            // Lead Operations
            get_leads,
            get_leads_by_city,
            delete_lead,
            update_lead,
            update_lead_status,
            export_leads_csv,
            get_lead_count,
            // Lead Analysis
            analyze_lead,
            analyze_leads_batch,
            extract_links,
            add_manual_lead,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
