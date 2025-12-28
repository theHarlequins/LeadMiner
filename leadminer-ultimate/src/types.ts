// TypeScript types for LeadMiner
// Matches the Rust EnrichedLead struct

export interface EnrichedLead {
    id: number;
    name: string;
    address: string;
    city: string;
    phones: string[];
    emails: string[];
    website_url: string | null;
    instagram_url: string | null;
    facebook_url: string | null;
    tiktok_url: string | null;
    business_type: string;
    price_segment: string;
    main_categories: string[];
    sells_winter_shoes: boolean;
    vibe_description: string;
    owner_name: string | null;
    risk_factor: string;
    status: string;
    ai_failed: boolean;
    created_at: string;
}

export interface RawLead {
    name: string;
    address: string;
    city: string;
    entry_url: string | null;
    google_maps_text: string | null;
}

export interface AppSettings {
    openrouter_api_key: string;
    model_id: string;
    system_prompt: string;
    auto_export_csv: boolean;
    export_path: string;
}

export interface OpenRouterModel {
    id: string;
    name: string;
    pricing: {
        prompt: string;
        completion: string;
    };
}

export type PriceSegment = 'Low' | 'Mid' | 'Premium' | 'Luxury' | 'Unknown';

export const getPriceSegmentClass = (segment: PriceSegment | string): string => {
    switch (segment.toLowerCase()) {
        case 'low':
            return 'badge-low';
        case 'mid':
            return 'badge-mid';
        case 'premium':
            return 'badge-premium';
        case 'luxury':
            return 'badge-luxury';
        default:
            return 'bg-gray-500 text-white px-3 py-1 rounded-full text-xs';
    }
};

export type Tab = 'dashboard' | 'mining' | 'settings';
