'use client';

import React, { useState, useEffect } from 'react';

interface BuybackEvent {
  id: string;
  mint: string;
  tokenName: string;
  solSpent: number;
  tokensAcquired: number;
  tokensBurned: number;
  totalBurnedAllTime: number;
  transactionSignature: string;
  timestamp: string;
}

export default function BuybackFeed() {
  const [events, setEvents] = useState<BuybackEvent[]>([]);
  const [stats, setStats] = useState({
    totalBurned: 0,
    totalBuybacks: 0,
    totalSolSpent: 0,
  });
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    // TODO: Fetch buyback events from API or websocket
    const mockEvents: BuybackEvent[] = [
      {
        id: '1',
        mint: 'ExmPL3Fomo11111111111111111111111111111fomo',
        tokenName: 'Example Token',
        solSpent: 5.5,
        tokensAcquired: 5500000,
        tokensBurned: 5500000,
        totalBurnedAllTime: 15500000,
        transactionSignature: 'abc123xyz789...',
        timestamp: new Date().toISOString(),
      },
    ];
    setEvents(mockEvents);
    setStats({
      totalBurned: 15500000,
      totalBuybacks: 3,
      totalSolSpent: 12.5,
    });
    setLoading(false);
  }, []);

  if (loading) {
    return <div className="text-center py-12">Loading buyback events...</div>;
  }

  return (
    <div className="space-y-8">
      {/* Stats */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        <div className="bg-white rounded-lg shadow-lg p-6">
          <p className="text-gray-600 text-sm font-semibold mb-2">Total Tokens Burned</p>
          <p className="text-3xl font-bold text-purple-600">
            {(stats.totalBurned / 1_000_000).toFixed(2)}M
          </p>
        </div>
        <div className="bg-white rounded-lg shadow-lg p-6">
          <p className="text-gray-600 text-sm font-semibold mb-2">Total Buybacks</p>
          <p className="text-3xl font-bold text-purple-600">{stats.totalBuybacks}</p>
        </div>
        <div className="bg-white rounded-lg shadow-lg p-6">
          <p className="text-gray-600 text-sm font-semibold mb-2">Total SOL Allocated</p>
          <p className="text-3xl font-bold text-purple-600">◎ {stats.totalSolSpent.toFixed(2)}</p>
        </div>
      </div>

      {/* Buyback Events Feed */}
      <div className="bg-white rounded-lg shadow-lg p-6">
        <h2 className="text-2xl font-bold mb-6 text-gray-900">Recent Buyback & Burn Events</h2>

        <div className="space-y-4">
          {events.map((event) => (
            <div
              key={event.id}
              className="border border-gray-200 rounded-lg p-4 hover:border-purple-300 transition-colors"
            >
              <div className="flex justify-between items-start mb-3">
                <div>
                  <h3 className="font-bold text-gray-900">{event.tokenName}</h3>
                  <p className="text-sm text-gray-500">
                    {new Date(event.timestamp).toLocaleString()}
                  </p>
                </div>
                <a
                  href={`https://solscan.io/tx/${event.transactionSignature}`}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="text-sm text-purple-600 hover:text-purple-800 font-medium"
                >
                  View Tx
                </a>
              </div>

              <div className="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
                <div>
                  <p className="text-gray-600">SOL Spent</p>
                  <p className="font-semibold text-gray-900">◎ {event.solSpent.toFixed(2)}</p>
                </div>
                <div>
                  <p className="text-gray-600">Tokens Acquired</p>
                  <p className="font-semibold text-gray-900">
                    {(event.tokensAcquired / 1_000_000).toFixed(2)}M
                  </p>
                </div>
                <div>
                  <p className="text-gray-600">Tokens Burned</p>
                  <p className="font-semibold text-green-600">
                    🔥 {(event.tokensBurned / 1_000_000).toFixed(2)}M
                  </p>
                </div>
                <div>
                  <p className="text-gray-600">Total Burned</p>
                  <p className="font-semibold text-gray-900">
                    {(event.totalBurnedAllTime / 1_000_000).toFixed(2)}M
                  </p>
                </div>
              </div>
            </div>
          ))}
        </div>

        {events.length === 0 && (
          <div className="text-center py-8 text-gray-600">
            No buyback events yet. Check back soon!
          </div>
        )}
      </div>

      {/* Information Box */}
      <div className="bg-blue-50 border border-blue-200 rounded-lg p-6">
        <h3 className="font-bold text-blue-900 mb-3">About Buyback & Burn</h3>
        <ul className="text-sm text-blue-800 space-y-2">
          <li>✓ Automated process - no manual triggers needed</li>
          <li>✓ 50% of trading fees routed to buyback vault</li>
          <li>✓ Executes on schedule (every 24 hours)</li>
          <li>✓ Tokens are burned using SPL Token burn instruction (reduces official supply)</li>
          <li>✓ All events logged on-chain for full transparency</li>
        </ul>
      </div>
    </div>
  );
}
