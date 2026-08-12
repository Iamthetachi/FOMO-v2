'use client';

import React, { useState } from 'react';
import Layout from '@/components/Layout';
import LaunchFlow from '@/components/LaunchFlow';
import TokenExplorer from '@/components/TokenExplorer';
import BuybackFeed from '@/components/BuybackFeed';

export default function Home() {
  const [activeTab, setActiveTab] = useState<'launch' | 'explore' | 'buyback'>('launch');

  return (
    <Layout>
      <div className="max-w-6xl mx-auto">
        {/* Tab Navigation */}
        <div className="flex gap-4 mb-8 border-b border-gray-200">
          <button
            onClick={() => setActiveTab('launch')}
            className={`px-4 py-2 font-semibold transition-colors ${
              activeTab === 'launch'
                ? 'text-purple-600 border-b-2 border-purple-600'
                : 'text-gray-600 hover:text-gray-900'
            }`}
          >
            Launch Token
          </button>
          <button
            onClick={() => setActiveTab('explore')}
            className={`px-4 py-2 font-semibold transition-colors ${
              activeTab === 'explore'
                ? 'text-purple-600 border-b-2 border-purple-600'
                : 'text-gray-600 hover:text-gray-900'
            }`}
          >
            Token Explorer
          </button>
          <button
            onClick={() => setActiveTab('buyback')}
            className={`px-4 py-2 font-semibold transition-colors ${
              activeTab === 'buyback'
                ? 'text-purple-600 border-b-2 border-purple-600'
                : 'text-gray-600 hover:text-gray-900'
            }`}
          >
            Buyback Feed
          </button>
        </div>

        {/* Tab Content */}
        <div className="py-8">
          {activeTab === 'launch' && <LaunchFlow />}
          {activeTab === 'explore' && <TokenExplorer />}
          {activeTab === 'buyback' && <BuybackFeed />}
        </div>
      </div>
    </Layout>
  );
}
