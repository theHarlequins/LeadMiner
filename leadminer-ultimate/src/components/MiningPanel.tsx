// MiningPanel.tsx - Lead Mining Controls
// Search query input, start/stop, and progress display

import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { EnrichedLead } from '../types';

export function MiningPanel() {
    const [city, setCity] = useState('');
    const [websiteUrl, setWebsiteUrl] = useState('');
    const [businessName, setBusinessName] = useState('');
    const [address, setAddress] = useState('');

    const [isAnalyzing, setIsAnalyzing] = useState(false);
    const [logs, setLogs] = useState<string[]>([]);
    const [results, setResults] = useState<EnrichedLead[]>([]);

    const addLog = (message: string) => {
        const timestamp = new Date().toLocaleTimeString();
        setLogs(prev => [...prev.slice(-50), `[${timestamp}] ${message}`]);
    };

    const analyzeUrl = async () => {
        if (!websiteUrl || !businessName) {
            addLog('❌ Please enter business name and website URL');
            return;
        }

        setIsAnalyzing(true);
        addLog(`🔍 Analyzing: ${businessName}`);
        addLog(`🌐 Fetching: ${websiteUrl}`);

        try {
            const result = await invoke<EnrichedLead>('analyze_lead', {
                name: businessName,
                address: address || 'Unknown',
                city: city || 'Unknown',
                websiteUrl: websiteUrl,
            });

            addLog(`✅ Successfully analyzed: ${result.name}`);
            addLog(`📊 Price Segment: ${result.price_segment}`);
            addLog(`🏪 Business Type: ${result.business_type}`);

            if (result.phones.length > 0) {
                addLog(`📞 Phones found: ${result.phones.join(', ')}`);
            }
            if (result.instagram_url) {
                addLog(`📷 Instagram: ${result.instagram_url}`);
            }

            setResults(prev => [result, ...prev]);
        } catch (err) {
            addLog(`❌ Error: ${String(err)}`);
        } finally {
            setIsAnalyzing(false);
        }
    };

    const clearLogs = () => setLogs([]);

    return (
        <div className="p-6">
            <h1 className="text-2xl font-bold text-white mb-6">Lead Mining</h1>

            <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
                {/* Input Panel */}
                <div className="neu-card">
                    <h2 className="text-lg font-semibold text-white mb-4">Manual Lead Analysis</h2>
                    <p className="text-sm text-gray-400 mb-4">
                        Enter a business website to analyze with AI
                    </p>

                    <div className="space-y-4">
                        <div>
                            <label className="block text-sm text-gray-400 mb-1">Business Name *</label>
                            <input
                                type="text"
                                value={businessName}
                                onChange={(e) => setBusinessName(e.target.value)}
                                placeholder="e.g., Shoe Paradise"
                                className="neu-input"
                            />
                        </div>

                        <div>
                            <label className="block text-sm text-gray-400 mb-1">Website URL *</label>
                            <input
                                type="url"
                                value={websiteUrl}
                                onChange={(e) => setWebsiteUrl(e.target.value)}
                                placeholder="https://example.com"
                                className="neu-input"
                            />
                        </div>

                        <div className="grid grid-cols-2 gap-4">
                            <div>
                                <label className="block text-sm text-gray-400 mb-1">City</label>
                                <input
                                    type="text"
                                    value={city}
                                    onChange={(e) => setCity(e.target.value)}
                                    placeholder="Kyiv"
                                    className="neu-input"
                                />
                            </div>
                            <div>
                                <label className="block text-sm text-gray-400 mb-1">Address</label>
                                <input
                                    type="text"
                                    value={address}
                                    onChange={(e) => setAddress(e.target.value)}
                                    placeholder="Optional"
                                    className="neu-input"
                                />
                            </div>
                        </div>

                        <button
                            onClick={analyzeUrl}
                            disabled={isAnalyzing}
                            className={`w-full neu-btn-accent py-3 font-semibold ${isAnalyzing ? 'opacity-50 cursor-not-allowed' : ''
                                }`}
                        >
                            {isAnalyzing ? '⏳ Analyzing...' : '🔍 Analyze with AI'}
                        </button>
                    </div>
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
