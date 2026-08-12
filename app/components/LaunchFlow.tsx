'use client';

import React, { useState } from 'react';
import { useWallet } from '@solana/wallet-adapter-react';

export default function LaunchFlow() {
  const { connected } = useWallet();
  const [formData, setFormData] = useState({
    tokenName: '',
    tokenSymbol: '',
    description: '',
    imageUrl: '',
    initialSupply: '1000000000', // 1B default
  });
  const [isLaunching, setIsLaunching] = useState(false);

  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    const { name, value } = e.target;
    setFormData((prev) => ({ ...prev, [name]: value }));
  };

  const handleLaunch = async () => {
    if (!connected) {
      alert('Please connect your wallet');
      return;
    }

    setIsLaunching(true);
    try {
      // TODO: Implement actual launch flow
      // 1. Request vanity address from grinder
      // 2. Create mint with token-factory program
      // 3. Initialize bonding curve
      // 4. Burn dev allocation
      console.log('Launching token:', formData);
      alert('Launch successful! (TODO: Implement)');
    } catch (error) {
      console.error('Launch failed:', error);
      alert('Launch failed. See console for details.');
    } finally {
      setIsLaunching(false);
    }
  };

  return (
    <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
      {/* Form */}
      <div className="bg-white rounded-lg shadow-lg p-8">
        <h2 className="text-2xl font-bold mb-6 text-gray-900">Launch Your Token</h2>

        <div className="space-y-4">
          <div>
            <label className="block text-sm font-medium text-gray-700 mb-2">
              Token Name
            </label>
            <input
              type="text"
              name="tokenName"
              value={formData.tokenName}
              onChange={handleInputChange}
              placeholder="e.g., Doge Moon"
              className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-500"
            />
          </div>

          <div>
            <label className="block text-sm font-medium text-gray-700 mb-2">
              Token Symbol
            </label>
            <input
              type="text"
              name="tokenSymbol"
              value={formData.tokenSymbol}
              onChange={handleInputChange}
              placeholder="e.g., MOON"
              maxLength={10}
              className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-500"
            />
          </div>

          <div>
            <label className="block text-sm font-medium text-gray-700 mb-2">
              Description
            </label>
            <textarea
              name="description"
              value={formData.description}
              onChange={handleInputChange}
              placeholder="Tell us about your token..."
              rows={4}
              className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-500"
            />
          </div>

          <div>
            <label className="block text-sm font-medium text-gray-700 mb-2">
              Image URL
            </label>
            <input
              type="text"
              name="imageUrl"
              value={formData.imageUrl}
              onChange={handleInputChange}
              placeholder="https://..."
              className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-500"
            />
          </div>

          <div>
            <label className="block text-sm font-medium text-gray-700 mb-2">
              Initial Supply
            </label>
            <input
              type="text"
              name="initialSupply"
              value={formData.initialSupply}
              onChange={handleInputChange}
              placeholder="1000000000"
              className="w-full px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-500"
            />
          </div>

          <button
            onClick={handleLaunch}
            disabled={isLaunching || !connected}
            className="w-full bg-purple-600 hover:bg-purple-700 disabled:bg-gray-400 text-white font-bold py-3 rounded-lg transition-colors"
          >
            {isLaunching ? 'Launching...' : 'Launch Token (0 SOL)'}
          </button>

          {!connected && (
            <p className="text-center text-sm text-red-600">Please connect your wallet to launch</p>
          )}
        </div>
      </div>

      {/* Info */}
      <div className="space-y-6">
        <div className="bg-blue-50 border border-blue-200 rounded-lg p-6">
          <h3 className="font-bold text-blue-900 mb-2">How It Works</h3>
          <ol className="text-sm text-blue-800 space-y-2 list-decimal list-inside">
            <li>Generate vanity address ending in "fomo"</li>
            <li>Create token mint with your name/symbol</li>
            <li>Initialize bonding curve with 0 launch fees</li>
            <li>Dev allocation automatically burned</li>
            <li>Start trading on the curve!</li>
          </ol>
        </div>

        <div className="bg-green-50 border border-green-200 rounded-lg p-6">
          <h3 className="font-bold text-green-900 mb-2">Benefits</h3>
          <ul className="text-sm text-green-800 space-y-2 list-disc list-inside">
            <li>Zero launch fees</li>
            <li>No dev allocation (all burned)</li>
            <li>Automated buyback-and-burn</li>
            <li>Vanity "fomo" address</li>
            <li>AMM graduation support</li>
          </ul>
        </div>

        <div className="bg-purple-50 border border-purple-200 rounded-lg p-6">
          <h3 className="font-bold text-purple-900 mb-2">Tokenomics</h3>
          <p className="text-sm text-purple-800">
            Launch fees: <span className="font-bold">0%</span><br/>
            Trading fee: <span className="font-bold">2-5%</span> (configurable)<br/>
            Buyback allocation: <span className="font-bold">50%</span> of fees<br/>
          </p>
        </div>
      </div>
    </div>
  );
}
