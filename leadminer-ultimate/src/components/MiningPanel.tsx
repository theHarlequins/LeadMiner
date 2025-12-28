// MiningPanel.tsx - Lead Mining Controls
// Search query input, start/stop, and progress display

import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { EnrichedLead } from '../types';

export function MiningPanel() {
    const [city, setCity] = useState('');
    const [bulkUrls, setBulkUrls] = useState('');
    const [discoveryUrl, setDiscoveryUrl] = useState('');
    const [isAnalyzing, setIsAnalyzing] = useState(false);
    const [activeTab, setActiveTab] = useState<'bulk' | 'discovery'>('bulk');
    const [logs, setLogs] = useState<string[]>([]);
    const [results, setResults] = useState<EnrichedLead[]>([]);

    const addLog = (message: string) => {
        const timestamp = new Date().toLocaleTimeString();
        setLogs(prev => [...prev.slice(-100), `[${timestamp}] ${message}`]);
    };

    const processBulk = async () => {
        const urls = bulkUrls.split('\n').map(u => u.trim()).filter(u => u.length > 0);
        if (urls.length === 0) {
            addLog('❌ No URLs provided for analysis');
            return;
        }

        setIsAnalyzing(true);
        addLog(`🚀 Starting bulk analysis of ${urls.length} URLs...`);

        // We'll process them strictly one by one or in small batches to avoid rate limits
        // but the backend `analyze_leads_batch` is already parallel.
        // Let's use the batch command for speed.

        const rawLeads = urls.map(url => ({
            name: 'Unidentified Business', // AI will identify
            address: 'Unknown',
            city: city || 'Various',
            entry_url: url,
            google_maps_text: null
        }));

        try {
            const enrichedLeads = await invoke<EnrichedLead[]>('analyze_leads_batch', {
                leads: rawLeads
            });

            const successCount = enrichedLeads.filter(l => !l.ai_failed).length;
            addLog(`✅ Batch complete. Successfully enriched ${successCount}/${urls.length} leads.`);
            setResults(prev => [...enrichedLeads, ...prev]);
        } catch (err) {
            addLog(`❌ Batch error: ${String(err)}`);
        } finally {
            setIsAnalyzing(false);
        }
    };

    const handleDiscovery = async () => {
        if (!discoveryUrl) return;
        setIsAnalyzing(true);
        addLog(`🔍 Extracting links from: ${discoveryUrl.substring(0, 50)}...`);

        try {
            const links = await invoke<string[]>('extract_links', { url: discoveryUrl });
            addLog(`✨ Found ${links.length} potential business links.`);
            if (links.length > 0) {
                setBulkUrls(prev => prev + (prev ? '\n' : '') + links.join('\n'));
                addLog(`📝 Added ${links.length} links to the Bulk Import list. Switching tabs...`);
                setTimeout(() => setActiveTab('bulk'), 1500);
            }
        } catch (err) {
            addLog(`❌ Discovery error: ${String(err)}`);
        } finally {
            setIsAnalyzing(false);
        }
    };

    const clearLogs = () => setLogs([]);

    return (
        <div className="p-6">
            <div className="flex justify-between items-center mb-6">
                <h1 className="text-2xl font-bold text-white">Lead Mining</h1>
                <div className="flex gap-2 bg-neu-dark p-1 rounded-xl">
                    <button
                        onClick={() => setActiveTab('bulk')}
                        className={`px-4 py-1.5 rounded-lg text-sm transition-all ${activeTab === 'bulk' ? 'bg-neu-light text-accent shadow-glow' : 'text-gray-500'}`}
                    >
                        Bulk Import
                    </button>
                    <button
                        onClick={() => setActiveTab('discovery')}
                        className={`px-4 py-1.5 rounded-lg text-sm transition-all ${activeTab === 'discovery' ? 'bg-neu-light text-accent shadow-glow' : 'text-gray-500'}`}
                    >
                        Discovery
                    </button>
                </div>
            </div>

            <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
                {/* Input Panel */}
                <div className="neu-card">
                    {activeTab === 'bulk' ? (
                        <>
                            <h2 className="text-lg font-semibold text-white mb-2">Bulk Enrichment</h2>
                            <p className="text-sm text-gray-400 mb-4">
                                Paste a list of URLs (one per line). AI will discover names, contacts, and vibes.
                            </p>

                            <div className="space-y-4">
                                <div>
                                    <label className="block text-sm text-gray-400 mb-1">Target City (Optional)</label>
                                    <input
                                        type="text"
                                        value={city}
                                        onChange={(e) => setCity(e.target.value)}
                                        placeholder="e.g., Kyiv"
                                        className="neu-input"
                                    />
                                </div>

                                <div>
                                    <label className="block text-sm text-gray-400 mb-1">URLs List</label>
                                    <textarea
                                        value={bulkUrls}
                                        onChange={(e) => setBulkUrls(e.target.value)}
                                        placeholder="https://example1.com&#10;https://example2.com&#10;..."
                                        className="neu-input h-64 font-mono text-xs resize-none"
                                    />
                                </div>

                                <button
                                    onClick={processBulk}
                                    disabled={isAnalyzing}
                                    className={`w-full neu-btn-accent py-3 font-semibold ${isAnalyzing ? 'opacity-50 cursor-not-allowed' : ''
                                        }`}
                                >
                                    {isAnalyzing ? `⏳ Processing Batches...` : `🚀 Analyze All ${bulkUrls.split('\n').filter(u => u.trim()).length} Leads`}
                                </button>
                            </div>
                        </>
                    ) : (
                        <>
                            <h2 className="text-lg font-semibold text-white mb-2">Automated Discovery</h2>
                            <p className="text-sm text-gray-400 mb-4">
                                Enter a Google Maps/Search URL. We will extract all business links for you.
                            </p>
                            <div className="neu-inset bg-amber-900/10 border border-amber-500/20 p-4 mb-4">
                                <p className="text-xs text-amber-300">
                                    💡 <strong>Tip:</strong> Search on Google, copy the URL of the results page, and paste it below.
                                    LeadMiner will "click" through and find the actual business websites.
                                </p>
                            </div>

                            <div className="space-y-4">
                                <div className="space-y-4">
                                    <input
                                        type="text"
                                        value={discoveryUrl}
                                        onChange={(e) => setDiscoveryUrl(e.target.value)}
                                        placeholder="Paste Google Search / Maps URL here..."
                                        className="neu-input"
                                    />
                                    <button
                                        onClick={handleDiscovery}
                                        disabled={isAnalyzing || !discoveryUrl}
                                        className={`w-full neu-btn py-3 text-accent font-semibold ${isAnalyzing ? 'opacity-50' : ''}`}
                                    >
                                        {isAnalyzing ? '⏳ Extracting...' : '🔍 Extract Links from Page'}
                                    </button>
                                </div>
                            </div>
                        </>
                    )}
                </div>

                {/* Log Panel */}
                <div className="neu-card">
                    <div className="flex justify-between items-center mb-4">
                        <h2 className="text-lg font-semibold text-white">Activity Log</h2>
                        <button onClick={clearLogs} className="text-sm text-gray-400 hover:text-white">
                            Clear
                        </button>
                    </div>

                    <div className="neu-inset h-80 overflow-auto font-mono text-sm">
                        {logs.length === 0 ? (
                            <p className="text-gray-500 text-center py-8">
                                Logs will appear here...
                            </p>
                        ) : (
                            logs.map((log, i) => (
                                <div key={i} className="py-1 text-gray-300">
                                    {log}
                                </div>
                            ))
                        )}
                    </div>
                </div>
            </div>

            {/* Results */}
            {results.length > 0 && (
                <div className="mt-6">
                    <h2 className="text-lg font-semibold text-white mb-4">
                        Recent Results ({results.length})
                    </h2>
                    <div className="space-y-4">
                        {results.map((lead, i) => (
                            <div key={i} className="neu-card p-4">
                                <div className="flex justify-between items-start">
                                    <div>
                                        <h3 className="font-semibold text-white">{lead.name}</h3>
                                        <p className="text-sm text-gray-400">{lead.city}</p>
                                        {lead.vibe_description && (
                                            <p className="text-sm text-cyan-300 italic mt-2">
                                                "{lead.vibe_description}"
                                            </p>
                                        )}
                                    </div>
                                    <div className="text-right">
                                        <span className={`text-xs px-2 py-1 rounded ${lead.price_segment === 'Low' ? 'bg-green-500/20 text-green-400' :
                                            lead.price_segment === 'Mid' ? 'bg-blue-500/20 text-blue-400' :
                                                lead.price_segment === 'Premium' ? 'bg-yellow-500/20 text-yellow-400' :
                                                    lead.price_segment === 'Luxury' ? 'bg-purple-500/20 text-purple-400' :
                                                        'bg-gray-500/20 text-gray-400'
                                            }`}>
                                            {lead.price_segment}
                                        </span>
                                        <p className="text-xs text-gray-500 mt-1">{lead.business_type}</p>
                                    </div>
                                </div>
                                <div className="flex flex-wrap gap-2 mt-3">
                                    {lead.phones.map((p, j) => (
                                        <span key={j} className="text-xs bg-neu-light px-2 py-1 rounded text-gray-300">
                                            📞 {p}
                                        </span>
                                    ))}
                                    {lead.instagram_url && (
                                        <span className="text-xs bg-pink-500/20 px-2 py-1 rounded text-pink-400">
                                            📷 Instagram
                                        </span>
                                    )}
                                </div>
                            </div>
                        ))}
                    </div>
                </div>
            )}
        </div>
    );
}
