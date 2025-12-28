// Dashboard.tsx - Main Lead Display Dashboard
// Shows all leads in a grid with search and filters

import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { LeadCard } from './LeadCard';
import { EnrichedLead } from '../types';

export function Dashboard() {
    const [leads, setLeads] = useState<EnrichedLead[]>([]);
    const [filteredLeads, setFilteredLeads] = useState<EnrichedLead[]>([]);
    const [searchQuery, setSearchQuery] = useState('');
    const [priceFilter, setPriceFilter] = useState<string>('all');
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState<string | null>(null);

    // Fetch leads on mount
    useEffect(() => {
        fetchLeads();
    }, []);

    // Apply filters
    useEffect(() => {
        let result = leads;

        // Search filter
        if (searchQuery) {
            const q = searchQuery.toLowerCase();
            result = result.filter(l =>
                l.name.toLowerCase().includes(q) ||
                l.city.toLowerCase().includes(q) ||
                l.address.toLowerCase().includes(q) ||
                l.vibe_description.toLowerCase().includes(q)
            );
        }

        // Price filter
        if (priceFilter !== 'all') {
            result = result.filter(l => l.price_segment.toLowerCase() === priceFilter);
        }

        setFilteredLeads(result);
    }, [leads, searchQuery, priceFilter]);

    const fetchLeads = async () => {
        setLoading(true);
        try {
            const data = await invoke<EnrichedLead[]>('get_leads');
            setLeads(data);
            setError(null);
        } catch (err) {
            setError(String(err));
        } finally {
            setLoading(false);
        }
    };

    const handleDelete = async (id: number) => {
        try {
            await invoke('delete_lead', { id });
            setLeads(prev => prev.filter(l => l.id !== id));
        } catch (err) {
            console.error('Failed to delete lead:', err);
        }
    };

    const exportToCSV = async () => {
        try {
            await invoke('export_leads_csv', { path: 'leads_export.csv' });
            alert('Exported to leads_export.csv');
        } catch (err) {
            console.error('Export failed:', err);
        }
    };

    return (
        <div className="p-6">
            {/* Header */}
            <div className="flex justify-between items-center mb-6">
                <div>
                    <h1 className="text-2xl font-bold text-white">Lead Dashboard</h1>
                    <p className="text-gray-400">{leads.length} leads collected</p>
                </div>
                <div className="flex gap-3">
                    <button onClick={fetchLeads} className="neu-btn">
                        🔄 Refresh
                    </button>
                    <button onClick={exportToCSV} className="neu-btn-accent">
                        📥 Export CSV
                    </button>
                </div>
            </div>

            {/* Filters */}
            <div className="flex gap-4 mb-6">
                {/* Search */}
                <div className="flex-1">
                    <input
                        type="text"
                        placeholder="Search leads..."
                        value={searchQuery}
                        onChange={(e) => setSearchQuery(e.target.value)}
                        className="neu-input"
                    />
                </div>

                {/* Price Filter */}
                <select
                    value={priceFilter}
                    onChange={(e) => setPriceFilter(e.target.value)}
                    className="neu-input w-40"
                >
                    <option value="all">All Prices</option>
                    <option value="low">Low</option>
                    <option value="mid">Mid</option>
                    <option value="premium">Premium</option>
                    <option value="luxury">Luxury</option>
                </select>
            </div>

            {/* Error */}
            {error && (
                <div className="neu-inset bg-red-900/20 border border-red-500/30 mb-6">
                    <p className="text-red-400">{error}</p>
                </div>
            )}

            {/* Loading */}
            {loading ? (
                <div className="flex justify-center items-center h-64">
                    <div className="text-cyan-400 animate-pulse">Loading leads...</div>
                </div>
            ) : filteredLeads.length === 0 ? (
                <div className="neu-inset text-center py-12">
                    <p className="text-gray-400">No leads found</p>
                    <p className="text-sm text-gray-500 mt-2">
                        Start mining to collect leads or adjust your filters
                    </p>
                </div>
            ) : (
                /* Lead Grid */
                <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
                    {filteredLeads.map(lead => (
                        <LeadCard
                            key={lead.id}
                            lead={lead}
                            onDelete={handleDelete}
                        />
                    ))}
                </div>
            )}
        </div>
    );
}
