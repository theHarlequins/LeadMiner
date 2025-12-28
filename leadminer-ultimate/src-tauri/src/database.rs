// database.rs - SQLite Database Operations for Lead Storage
//
// Handles all database interactions using sqlx:
// - Database initialization and migrations
// - CRUD operations for leads
// - CSV export functionality

use sqlx::{sqlite::SqlitePool, Row};
use std::path::PathBuf;

use crate::models::{EnrichedLead, LeadRow};

const DATABASE_FILE: &str = "leadminer.db";

/// Database manager for lead storage
#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    /// Initialize the database connection and create tables
    pub async fn new(app_dir: PathBuf) -> Result<Self, String> {
        let db_path = app_dir.join(DATABASE_FILE);
        let db_url = format!("sqlite:{}?mode=rwc", db_path.display());

        let pool = SqlitePool::connect(&db_url)
            .await
            .map_err(|e| format!("Failed to connect to database: {}", e))?;

        // Run migrations
        Self::init_tables(&pool).await?;

        Ok(Self { pool })
    }

    /// Create database tables if they don't exist
    async fn init_tables(pool: &SqlitePool) -> Result<(), String> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS leads (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                address TEXT NOT NULL,
                city TEXT NOT NULL,
                phones TEXT NOT NULL DEFAULT '[]',
                emails TEXT NOT NULL DEFAULT '[]',
                website_url TEXT,
                instagram_url TEXT,
                facebook_url TEXT,
                tiktok_url TEXT,
                business_type TEXT NOT NULL DEFAULT 'Unknown',
                price_segment TEXT NOT NULL DEFAULT 'Unknown',
                main_categories TEXT NOT NULL DEFAULT '[]',
                sells_winter_shoes INTEGER NOT NULL DEFAULT 0,
                vibe_description TEXT NOT NULL DEFAULT '',
                owner_name TEXT,
                risk_factor TEXT NOT NULL DEFAULT 'Unknown',
                status TEXT NOT NULL DEFAULT 'New',
                ai_failed INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            )
            "#,
        )
        .execute(pool)
        .await
        .map_err(|e| format!("Failed to create leads table: {}", e))?;

        // Create indexes for faster searching
        sqlx::query(
            r#"CREATE INDEX IF NOT EXISTS idx_leads_city ON leads(city)"#,
        )
        .execute(pool)
        .await
        .ok();

        sqlx::query(
            r#"CREATE INDEX IF NOT EXISTS idx_leads_price_segment ON leads(price_segment)"#,
        )
        .execute(pool)
        .await
        .ok();

        Ok(())
    }

    /// Save a new lead to the database
    pub async fn save_lead(&self, lead: &EnrichedLead) -> Result<i64, String> {
        let row: LeadRow = lead.clone().into();

        let result = sqlx::query(
            r#"
            INSERT INTO leads (
                name, address, city, phones, emails,
                website_url, instagram_url, facebook_url, tiktok_url,
                business_type, price_segment, main_categories, sells_winter_shoes,
                vibe_description, owner_name, risk_factor, status, ai_failed, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
        )
        .bind(&row.name)
        .bind(&row.address)
        .bind(&row.city)
        .bind(&row.phones)
        .bind(&row.emails)
        .bind(&row.website_url)
        .bind(&row.instagram_url)
        .bind(&row.facebook_url)
        .bind(&row.tiktok_url)
        .bind(&row.business_type)
        .bind(&row.price_segment)
        .bind(&row.main_categories)
        .bind(row.sells_winter_shoes)
        .bind(&row.vibe_description)
        .bind(&row.owner_name)
        .bind(&row.risk_factor)
        .bind(&row.status)
        .bind(row.ai_failed)
        .bind(&row.created_at)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to save lead: {}", e))?;

        Ok(result.last_insert_rowid())
    }

    /// Update an existing lead
    pub async fn update_lead(&self, lead: &EnrichedLead) -> Result<(), String> {
        let row: LeadRow = lead.clone().into();

        sqlx::query(
            r#"
            UPDATE leads SET
                name = ?, address = ?, city = ?, phones = ?, emails = ?,
                website_url = ?, instagram_url = ?, facebook_url = ?, tiktok_url = ?,
                business_type = ?, price_segment = ?, main_categories = ?, sells_winter_shoes = ?,
                vibe_description = ?, owner_name = ?, risk_factor = ?, status = ?, ai_failed = ?
            WHERE id = ?
            "#,
        )
        .bind(&row.name)
        .bind(&row.address)
        .bind(&row.city)
        .bind(&row.phones)
        .bind(&row.emails)
        .bind(&row.website_url)
        .bind(&row.instagram_url)
        .bind(&row.facebook_url)
        .bind(&row.tiktok_url)
        .bind(&row.business_type)
        .bind(&row.price_segment)
        .bind(&row.main_categories)
        .bind(row.sells_winter_shoes)
        .bind(&row.vibe_description)
        .bind(&row.owner_name)
        .bind(&row.risk_factor)
        .bind(&row.status)
        .bind(row.ai_failed)
        .bind(row.id)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Failed to update lead: {}", e))?;

        Ok(())
    }

    /// Get all leads from the database
    pub async fn get_all_leads(&self) -> Result<Vec<EnrichedLead>, String> {
        let rows: Vec<LeadRow> = sqlx::query_as(
            r#"SELECT * FROM leads ORDER BY created_at DESC"#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch leads: {}", e))?;

        Ok(rows.into_iter().map(EnrichedLead::from).collect())
    }

    /// Get leads filtered by city
    pub async fn get_leads_by_city(&self, city: &str) -> Result<Vec<EnrichedLead>, String> {
        let rows: Vec<LeadRow> = sqlx::query_as(
            r#"SELECT * FROM leads WHERE city LIKE ? ORDER BY created_at DESC"#,
        )
        .bind(format!("%{}%", city))
        .fetch_all(&self.pool)
        .await
        .map_err(|e| format!("Failed to fetch leads by city: {}", e))?;

        Ok(rows.into_iter().map(EnrichedLead::from).collect())
    }

    /// Delete a lead by ID
    pub async fn delete_lead(&self, id: i64) -> Result<(), String> {
        sqlx::query(r#"DELETE FROM leads WHERE id = ?"#)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Failed to delete lead: {}", e))?;

        Ok(())
    }

    /// Export all leads to CSV
    pub async fn export_to_csv(&self, path: &str) -> Result<(), String> {
        let leads = self.get_all_leads().await?;

        let mut wtr = csv::Writer::from_path(path)
            .map_err(|e| format!("Failed to create CSV file: {}", e))?;

        // Write header
        wtr.write_record([
            "id", "name", "address", "city", "phones", "emails",
            "website_url", "instagram_url", "facebook_url", "tiktok_url",
            "business_type", "price_segment", "main_categories", "sells_winter_shoes",
            "vibe_description", "owner_name", "risk_factor", "status", "ai_failed", "created_at",
        ])
        .map_err(|e| format!("Failed to write CSV header: {}", e))?;

        // Write rows
        for lead in leads {
            wtr.write_record([
                lead.id.to_string(),
                lead.name,
                lead.address,
                lead.city,
                lead.phones.join("; "),
                lead.emails.join("; "),
                lead.website_url.unwrap_or_default(),
                lead.instagram_url.unwrap_or_default(),
                lead.facebook_url.unwrap_or_default(),
                lead.tiktok_url.unwrap_or_default(),
                lead.business_type,
                lead.price_segment,
                lead.main_categories.join("; "),
                lead.sells_winter_shoes.to_string(),
                lead.vibe_description,
                lead.owner_name.unwrap_or_default(),
                lead.risk_factor,
                lead.status,
                lead.ai_failed.to_string(),
                lead.created_at,
            ])
            .map_err(|e| format!("Failed to write CSV row: {}", e))?;
        }

        wtr.flush().map_err(|e| format!("Failed to flush CSV: {}", e))?;

        Ok(())
    }

    /// Get lead count
    pub async fn get_lead_count(&self) -> Result<i64, String> {
        let row: (i64,) = sqlx::query_as(r#"SELECT COUNT(*) FROM leads"#)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| format!("Failed to count leads: {}", e))?;

        Ok(row.0)
    }
}
