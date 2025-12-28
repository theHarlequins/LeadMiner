// App.tsx - Main Application with Tab Navigation
// LeadMiner - AI-First B2B Lead Generation Tool

import { useState } from 'react';
import { Dashboard } from './components/Dashboard';
import { MiningPanel } from './components/MiningPanel';
import { AiSettingsPanel } from './components/AiSettingsPanel';
import { Tab } from './types';
import './index.css';

function App() {
  const [activeTab, setActiveTab] = useState<Tab>('dashboard');

  const tabs: { id: Tab; label: string; icon: string }[] = [
    { id: 'dashboard', label: 'Dashboard', icon: '📊' },
    { id: 'mining', label: 'Mining', icon: '⛏️' },
    { id: 'settings', label: 'Settings', icon: '⚙️' },
  ];

  return (
    <div className="min-h-screen bg-gradient-to-br from-neu-bg to-neu-surface">
      {/* Header */}
      <header className="border-b border-neu-light/30">
        <div className="max-w-7xl mx-auto px-6 py-4 flex justify-between items-center">
          <div className="flex items-center gap-3">
            <div className="w-10 h-10 rounded-xl bg-gradient-to-br from-cyan-400 to-blue-500 flex items-center justify-center text-xl shadow-glow">
              💎
            </div>
            <div>
              <h1 className="text-xl font-bold text-white">LeadMiner</h1>
              <p className="text-xs text-gray-500">AI-First B2B Lead Generation</p>
            </div>
          </div>

          {/* Navigation Tabs */}
          <nav className="flex gap-2">
            {tabs.map(tab => (
              <button
                key={tab.id}
                onClick={() => setActiveTab(tab.id)}
                className={`px-4 py-2 rounded-xl font-medium transition-all duration-200 ${activeTab === tab.id
                    ? 'neu-btn-accent'
                    : 'neu-btn text-gray-400'
                  }`}
              >
                <span className="mr-2">{tab.icon}</span>
                {tab.label}
              </button>
            ))}
          </nav>
        </div>
      </header>

      {/* Main Content */}
      <main className="max-w-7xl mx-auto">
        {activeTab === 'dashboard' && <Dashboard />}
        {activeTab === 'mining' && <MiningPanel />}
        {activeTab === 'settings' && <AiSettingsPanel />}
      </main>

      {/* Footer */}
      <footer className="fixed bottom-0 left-0 right-0 py-2 text-center text-xs text-gray-600 border-t border-neu-light/20 bg-neu-bg/80 backdrop-blur-sm">
        LeadMiner v1.0 • Powered by OpenRouter AI
      </footer>
    </div>
  );
}

export default App;
