// LeadCard.tsx - Neumorphic Lead Display Card
// Shows lead details with price badge, vibe, and action buttons

import { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { EnrichedLead, getPriceSegmentClass } from '../types';

interface LeadCardProps {
    lead: EnrichedLead;
    onDelete?: (id: number) => void;
    onUpdate?: (lead: EnrichedLead) => void;
}

export function LeadCard({ lead, onDelete, onUpdate }: LeadCardProps) {
    const [currentStatus, setCurrentStatus] = useState(lead.status);

    const copyToClipboard = (text: string) => {
        navigator.clipboard.writeText(text);
    };

    const openUrl = (url: string) => {
        window.open(url, '_blank');
    };

    const handleStatusChange = async (newStatus: string) => {
        setCurrentStatus(newStatus);
        try {
            await invoke('update_lead_status', { id: lead.id, status: newStatus });
            if (onUpdate) {
                onUpdate({ ...lead, status: newStatus });
            }
        } catch (err) {
            console.error('Failed to update status:', err);
        }
    };

    return (
        <div className="neu-card animate-fade-in">
            {/* Header */}
            <div className="flex justify-between items-start mb-4">
                <div>
                    <h3 className="text-lg font-semibold text-white">{lead.name}</h3>
                    <p className="text-sm text-gray-400">{lead.address}, {lead.city}</p>
                </div>
                <span className={getPriceSegmentClass(lead.price_segment)}>
                    {lead.price_segment}
                </span>
            </div>

            {/* CRM Status Dropdown */}
            <div className="mb-4">
                <select
                    value={currentStatus}
                    onChange={(e) => handleStatusChange(e.target.value)}
                    className="neu-input text-xs py-1.5 h-auto bg-neu-light border-none cursor-pointer"
                >
                    <option value="New">🏷️ New</option>
                    <option value="Cold Call">📞 Cold Call</option>
                    <option value="Contacted">💬 Contacted</option>
                    <option value="Interested">⭐ Interested</option>
                    <option value="Not Interested">🚫 Not Interested</option>
                    <option value="Sold">💰 Sold</option>
                </select>
            </div>

            {/* Vibe Description */}
            {lead.vibe_description && (
                <div className="neu-inset mb-4">
                    <p className="text-sm text-cyan-300 italic">
                        "{lead.vibe_description}"
                    </p>
                </div>
            )}

            {/* Business Info */}
            <div className="grid grid-cols-2 gap-3 mb-4 text-sm">
                <div>
                    <span className="text-gray-500">Type:</span>
                    <span className="ml-2 text-white">{lead.business_type}</span>
                </div>
                <div>
                    <span className="text-gray-500">Winter Shoes:</span>
                    <span className={`ml-2 ${lead.sells_winter_shoes ? 'text-green-400' : 'text-gray-500'}`}>
                        {lead.sells_winter_shoes ? 'Yes ❄️' : 'No'}
                    </span>
                </div>
                {lead.owner_name && (
                    <div className="col-span-2">
                        <span className="text-gray-500">Owner:</span>
                        <span className="ml-2 text-white">{lead.owner_name}</span>
                    </div>
                )}
            </div>

            {/* Categories */}
            {lead.main_categories.length > 0 && (
                <div className="flex flex-wrap gap-2 mb-4">
                    {lead.main_categories.map((cat, i) => (
                        <span key={i} className="px-2 py-1 text-xs rounded bg-neu-light text-gray-300">
                            {cat}
                        </span>
                    ))}
                </div>
            )}

            {/* Contact & Social Actions */}
            <div className="flex flex-wrap gap-2">
                {/* Phones */}
                {lead.phones.map((phone, i) => (
                    <button
                        key={i}
                        onClick={() => copyToClipboard(phone)}
                        className="neu-btn text-sm flex items-center gap-1"
                        title="Copy phone"
                    >
                        📞 {phone.slice(-4)}
                    </button>
                ))}

                {/* Emails */}
                {lead.emails.map((email, i) => (
                    <button
                        key={i}
                        onClick={() => copyToClipboard(email)}
                        className="neu-btn text-sm"
                        title={email}
                    >
                        ✉️
                    </button>
                ))}

                {/* Website */}
                {lead.website_url && (
                    <button
                        onClick={() => openUrl(lead.website_url!)}
                        className="neu-btn text-sm"
                        title="Open Website"
                    >
                        🌐
                    </button>
                )}

                {/* Instagram */}
                {lead.instagram_url && (
                    <button
                        onClick={() => openUrl(lead.instagram_url!)}
                        className="neu-btn text-sm text-pink-400"
                        title="Open Instagram"
                    >
                        📷
                    </button>
                )}

                {/* Facebook */}
                {lead.facebook_url && (
                    <button
                        onClick={() => openUrl(lead.facebook_url!)}
                        className="neu-btn text-sm text-blue-400"
                        title="Open Facebook"
                    >
                        👤
                    </button>
                )}

                {/* TikTok */}
                {lead.tiktok_url && (
                    <button
                        onClick={() => openUrl(lead.tiktok_url!)}
                        className="neu-btn text-sm"
                        title="Open TikTok"
                    >
                        🎵
                    </button>
                )}
            </div>

            {/* Risk Indicator & Actions */}
            <div className="flex justify-between items-center mt-4 pt-4 border-t border-neu-light">
                <div className="flex items-center gap-2">
                    <span className={`w-2 h-2 rounded-full ${lead.risk_factor === 'Low' ? 'bg-green-400' :
                        lead.risk_factor === 'High' ? 'bg-red-400' : 'bg-yellow-400'
                        }`} />
                    <span className="text-xs text-gray-500">
                        Risk: {lead.risk_factor}
                    </span>
                    {lead.ai_failed && (
                        <span className="text-xs text-orange-400 ml-2">⚠️ AI Failed</span>
                    )}
                </div>

                {onDelete && (
                    <button
                        onClick={() => onDelete(lead.id)}
                        className="text-xs text-red-400 hover:text-red-300 transition-colors"
                    >
                        Delete
                    </button>
                )}
            </div>
        </div>
    );
}
