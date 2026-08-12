'use client';

import React, { useState, useEffect } from 'react';
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer } from 'recharts';

interface Token {
  id: string;
  name: string;
  symbol: string;
  mint: string;
  marketCap: number;
  volume24h: number;
  holders: number;
  createdAt: string;
  image?: string;
}

export default function TokenExplorer() {
  const [tokens, setTokens] = useState<Token[]>([]);
  const [sortBy, setSortBy] = useState<'marketCap' | 'volume' | 'age'>('marketCap');
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    // TODO: Fetch tokens from API
    const mockTokens: Token[] = [
      {
        id: '1',
        name: 'Example Token',
        symbol: 'EXM',
        mint: 'ExmPL3Fomo11111111111111111111111111111fomo',
        marketCap: 50000,
        volume24h: 12500,
        holders: 234,
        createdAt: '2024-01-15T10:30:00Z',
      },
      // More tokens would be populated from API
    ];
    setTokens(mockTokens);
    setLoading(false);
  }, []);

  const sortedTokens = [...tokens].sort((a, b) => {
    switch (sortBy) {
      case 'marketCap':
        return b.marketCap - a.marketCap;
      case 'volume':
        return b.volume24h - a.volume24h;
      case 'age':
        return new Date(a.createdAt).getTime() - new Date(b.createdAt).getTime();
      default:
        return 0;
    }
  });

  if (loading) {
    return <div className="text-center py-12">Loading tokens...</div>;
  }

  return (
    <div className="space-y-6">
      {/* Filters */}
      <div className="bg-white rounded-lg shadow-lg p-6">
        <h2 className="text-2xl font-bold mb-4 text-gray-900">Token Explorer</h2>
        <div className="flex gap-4 flex-wrap">
          <button
            onClick={() => setSortBy('marketCap')}
            className={`px-4 py-2 rounded-lg font-medium transition-colors ${
              sortBy === 'marketCap'
                ? 'bg-purple-600 text-white'
                : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
            }`}
          >
            Sort by Market Cap
          </button>
          <button
            onClick={() => setSortBy('volume')}
            className={`px-4 py-2 rounded-lg font-medium transition-colors ${
              sortBy === 'volume'
                ? 'bg-purple-600 text-white'
                : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
            }`}
          >
            Sort by Volume
          </button>
          <button
            onClick={() => setSortBy('age')}
            className={`px-4 py-2 rounded-lg font-medium transition-colors ${
              sortBy === 'age'
                ? 'bg-purple-600 text-white'
                : 'bg-gray-100 text-gray-700 hover:bg-gray-200'
            }`}
          >
            Sort by Age
          </button>
        </div>
      </div>

      {/* Token List */}
      <div className="space-y-4">
        {sortedTokens.map((token) => (
          <div
            key={token.id}
            className="bg-white rounded-lg shadow-lg p-6 hover:shadow-xl transition-shadow"
          >
            <div className="flex justify-between items-start mb-4">
              <div>
                <h3 className="text-xl font-bold text-gray-900">
                  {token.name} <span className="text-purple-600 text-sm">${token.symbol}</span>
                </h3>
                <p className="text-sm text-gray-500 font-mono">{token.mint}</p>
              </div>
              <div className="text-right">
                <p className="text-lg font-bold text-gray-900">
                  ${token.marketCap.toLocaleString()}
                </p>
                <p className="text-sm text-gray-600">Market Cap</p>
              </div>
            </div>

            <div className="grid grid-cols-3 gap-4">
              <div>
                <p className="text-sm text-gray-600">24h Volume</p>
                <p className="text-lg font-semibold text-gray-900">
                  ${token.volume24h.toLocaleString()}
                </p>
              </div>
              <div>
                <p className="text-sm text-gray-600">Holders</p>
                <p className="text-lg font-semibold text-gray-900">{token.holders}</p>
              </div>
              <div>
                <p className="text-sm text-gray-600">Created</p>
                <p className="text-lg font-semibold text-gray-900">
                  {new Date(token.createdAt).toLocaleDateString()}
                </p>
              </div>
            </div>
          </div>
        ))}
      </div>

      {tokens.length === 0 && (
        <div className="text-center py-12 bg-white rounded-lg shadow-lg">
          <p className="text-gray-600">No tokens found. Be the first to launch!</p>
        </div>
      )}
    </div>
  );
}
