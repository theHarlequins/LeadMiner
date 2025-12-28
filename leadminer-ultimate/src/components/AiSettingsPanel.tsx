// AiSettingsPanel.tsx - AI Configuration Panel
// OpenRouter API key, model selection, and prompt editing

import { useState, useEffect, Fragment } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Combobox, Transition, Switch } from '@headlessui/react';
import { AppSettings, OpenRouterModel } from '../types';

export function AiSettingsPanel() {
    const [settings, setSettings] = useState<AppSettings>({
        openrouter_api_key: '',
        model_id: 'google/gemini-2.0-flash-exp:free',
        system_prompt: '',
        auto_export_csv: true,
        export_path: 'leads_export.csv',
    });

    const [models, setModels] = useState<OpenRouterModel[]>([]);
    const [filteredModels, setFilteredModels] = useState<OpenRouterModel[]>([]);
    const [modelQuery, setModelQuery] = useState('');
    const [showApiKey, setShowApiKey] = useState(false);
    const [freeOnly, setFreeOnly] = useState(false);
    const [loading, setLoading] = useState(false);
    const [saveStatus, setSaveStatus] = useState<'idle' | 'saving' | 'saved' | 'error'>('idle');

    // Load settings on mount
    useEffect(() => {
        loadSettings();
    }, []);

    // Filter models
    useEffect(() => {
        let result = models;

        if (freeOnly) {
            result = result.filter(m => m.pricing.prompt === '0' && m.pricing.completion === '0');
        }

        if (modelQuery) {
            const q = modelQuery.toLowerCase();
            result = result.filter(m =>
                m.id.toLowerCase().includes(q) ||
                m.name.toLowerCase().includes(q)
            );
        }

        setFilteredModels(result);
    }, [models, freeOnly, modelQuery]);

    const loadSettings = async () => {
        try {
            const data = await invoke<AppSettings>('load_settings');
            setSettings(data);
        } catch (err) {
            console.error('Failed to load settings:', err);
        }
    };

    const fetchModels = async () => {
        if (!settings.openrouter_api_key) {
            alert('Please enter your API key first');
            return;
        }

        setLoading(true);
        try {
            const data = await invoke<OpenRouterModel[]>('fetch_models', {
                apiKey: settings.openrouter_api_key
            });
            setModels(data);
        } catch (err) {
            console.error('Failed to fetch models:', err);
            alert('Failed to fetch models: ' + String(err));
        } finally {
            setLoading(false);
        }
    };

    const saveSettings = async () => {
        setSaveStatus('saving');
        try {
            await invoke('save_settings', { settings });
            setSaveStatus('saved');
            setTimeout(() => setSaveStatus('idle'), 2000);
        } catch (err) {
            console.error('Failed to save settings:', err);
            setSaveStatus('error');
        }
    };

    const resetPrompt = async () => {
        try {
            const data = await invoke<AppSettings>('reset_prompt');
            setSettings(prev => ({ ...prev, system_prompt: data.system_prompt }));
        } catch (err) {
            console.error('Failed to reset prompt:', err);
        }
    };

    const isFreeModel = (model: OpenRouterModel) =>
        model.pricing.prompt === '0' && model.pricing.completion === '0';

    return (
        <div className="p-6 max-w-4xl mx-auto">
            <h1 className="text-2xl font-bold text-white mb-6">AI Settings</h1>

            <div className="space-y-6">
                {/* API Key Section */}
                <div className="neu-card">
                    <h2 className="text-lg font-semibold text-white mb-4">OpenRouter API Key</h2>
                    <div className="flex gap-3">
                        <div className="flex-1 relative">
                            <input
                                type={showApiKey ? 'text' : 'password'}
                                value={settings.openrouter_api_key}
                                onChange={(e) => setSettings(prev => ({
                                    ...prev,
                                    openrouter_api_key: e.target.value
                                }))}
                                placeholder="sk-or-..."
                                className="neu-input pr-10"
                            />
                            <button
                                onClick={() => setShowApiKey(!showApiKey)}
                                className="absolute right-3 top-1/2 -translate-y-1/2 text-gray-400 hover:text-white"
                            >
                                {showApiKey ? '👁️' : '👁️‍🗨️'}
                            </button>
                        </div>
                        <button
                            onClick={fetchModels}
                            disabled={loading}
                            className="neu-btn"
                        >
                            {loading ? '⏳' : '🔄'} Fetch Models
                        </button>
                    </div>
                    <p className="text-xs text-gray-500 mt-2">
                        Get your API key from <a href="https://openrouter.ai" target="_blank" className="text-cyan-400 hover:underline">openrouter.ai</a>
                    </p>
                </div>

                {/* Model Selection */}
                <div className="neu-card">
                    <div className="flex justify-between items-center mb-4">
                        <h2 className="text-lg font-semibold text-white">Model Selection</h2>
                        <div className="flex items-center gap-2">
                            <span className="text-sm text-gray-400">Free Only</span>
                            <Switch
                                checked={freeOnly}
                                onChange={setFreeOnly}
                                className={`${freeOnly ? 'neu-toggle-active' : ''} neu-toggle`}
                            >
                                <span className={`${freeOnly ? 'translate-x-6' : 'translate-x-1'} neu-toggle-knob`} />
                            </Switch>
                        </div>
                    </div>

                    <Combobox
                        value={settings.model_id}
                        onChange={(value) => setSettings(prev => ({ ...prev, model_id: value || '' }))}
                    >
                        <div className="relative">
                            <Combobox.Input
                                className="neu-input"
                                onChange={(e) => setModelQuery(e.target.value)}
                                displayValue={() => settings.model_id}
                                placeholder="Select or type model ID..."
                            />

                            <Transition
                                as={Fragment}
                                leave="transition ease-in duration-100"
                                leaveFrom="opacity-100"
                                leaveTo="opacity-0"
                            >
                                <Combobox.Options className="absolute mt-2 max-h-60 w-full overflow-auto rounded-xl bg-neu-surface shadow-neu-raised z-10">
                                    {filteredModels.length === 0 && modelQuery !== '' ? (
                                        <div className="px-4 py-3 text-gray-400">
                                            Nothing found. Type a custom model ID.
                                        </div>
                                    ) : (
                                        filteredModels.slice(0, 50).map((model) => (
                                            <Combobox.Option
                                                key={model.id}
                                                value={model.id}
                                                className={({ active }) =>
                                                    `px-4 py-3 cursor-pointer ${active ? 'bg-neu-light text-white' : 'text-gray-300'
                                                    }`
                                                }
                                            >
                                                <div className="flex justify-between items-center">
                                                    <div>
                                                        <span className="font-medium">{model.id}</span>
                                                        {model.name !== model.id && (
                                                            <span className="text-xs text-gray-500 ml-2">{model.name}</span>
                                                        )}
                                                    </div>
                                                    <span className={`text-xs px-2 py-0.5 rounded ${isFreeModel(model)
                                                            ? 'bg-green-500/20 text-green-400'
                                                            : 'bg-yellow-500/20 text-yellow-400'
                                                        }`}>
                                                        {isFreeModel(model) ? 'FREE' : '$'}
                                                    </span>
                                                </div>
                                            </Combobox.Option>
                                        ))
                                    )}
                                </Combobox.Options>
                            </Transition>
                        </div>
                    </Combobox>
                </div>

                {/* System Prompt */}
                <div className="neu-card">
                    <div className="flex justify-between items-center mb-4">
                        <h2 className="text-lg font-semibold text-white">System Prompt</h2>
                        <button onClick={resetPrompt} className="text-sm text-cyan-400 hover:text-cyan-300">
                            Reset to Default
                        </button>
                    </div>

                    <textarea
                        value={settings.system_prompt}
                        onChange={(e) => setSettings(prev => ({ ...prev, system_prompt: e.target.value }))}
                        className="neu-input h-64 font-mono text-sm resize-none"
                        placeholder="Enter system prompt for AI..."
                    />
                    <p className="text-xs text-gray-500 mt-2">
                        Customize how the AI extracts and interprets lead data
                    </p>
                </div>

                {/* Save Button */}
                <button
                    onClick={saveSettings}
                    className={`w-full neu-btn-accent py-4 text-lg font-semibold ${saveStatus === 'saving' ? 'opacity-50' : ''
                        }`}
                    disabled={saveStatus === 'saving'}
                >
                    {saveStatus === 'saving' ? 'Saving...' :
                        saveStatus === 'saved' ? '✓ Saved!' :
                            saveStatus === 'error' ? '✗ Error' :
                                '💾 Save Configuration'}
                </button>
            </div>
        </div>
    );
}
