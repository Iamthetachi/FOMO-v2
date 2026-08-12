# FOMO v2

 <img width="2172" height="724" alt="ChatGPT Image 12 août 2026, 20_25_16" src="https://github.com/user-attachments/assets/fffce31b-9796-4a92-ba48-4ac6d350acd4" />


A **community memecoin launchpad** built on Solana featuring:
- **Zero launch fees** for creators
- **Automated buyback-and-burn** mechanism
- **Vanity address suffix** ("fomo") for every token
- **Bonding curve** trading with AMM graduation
- **No dev allocation** (all tokens burned at launch)

```
                          ┌─────────────────┐
                          │  Token Creator  │
                          └────────┬────────┘
                                   │
                                   │ Launch with metadata
                                   ▼
                    ┌──────────────────────────────┐
                    │  Vanity Grinder Service      │
                    │  (finds "fomo" suffix addr)  │
                    └──────────────┬───────────────┘
                                   │
                                   │ Vanity keypair
                                   ▼
              ┌────────────────────────────────────────────┐
              │  Token Factory Program                     │
              │  - Create SPL mint                         │
              │  - Set metadata (name, symbol, image)      │
              └────────────────┬─────────────────────────┘
                               │
                               │ Mint address
                               ▼
        ┌──────────────────────────────────────────────────────┐
        │  Launchpad Program - Bonding Curve                   │
        │  - Initialize curve (fee %, buyback %)              │
        │  - Buy (mint tokens → collect SOL)                  │
        │  - Sell (burn tokens → return SOL)                  │
        │  - Graduate to AMM (when threshold reached)         │
        └──────────┬──────────────────────────────────────────┘
                   │
       ┌───────────┴────────────────┐
       │                            │
       ▼                            ▼
   Buyback Vault           Off-Chain Buyback Bot
   (PDA holds SOL)         (monitors & executes buybacks)
       │                            │
       └────────────┬───────────────┘
                    │
                    │ Periodic buybacks
                    ▼
            Burn Tokens
            (reduces supply)
```

## Architecture

### 1. Programs (`/programs`)

#### `fomo-launchpad` - Core bonding curve program
- **initialize_curve**: Set up new token with parameters
- **burn_dev_allocation**: Remove dev tokens (automatic at launch)
- **buy**: Purchase tokens on bonding curve
- **sell**: Sell tokens back to curve
- **graduate_to_amm**: Migrate to AMM pool when market cap threshold reached
- **buyback_and_burn**: Execute buyback transactions (called by bot)
- **update_curve_params**: Adjust fee percentages (creator only)

#### `fomo-token-factory` - SPL token creation
- **create_token**: Initialize mint with metadata
- **mint_to_creator**: Distribute initial supply
- **update_token_metadata**: Update name/symbol/URI

### 2. Vanity Grinder (`/vanity-grinder`)
Rust CLI that generates keypairs until finding one ending in "fomo" suffix.
- Multi-threaded key generation
- Pre-generated pool to avoid user wait times
- HTTP server mode for on-demand requests

### 3. Buyback Bot (`/buyback-bot`)
TypeScript/Node.js service that:
- Monitors buyback vault PDA balances
- Executes swaps on AMM pools to acquire tokens
- Burns acquired tokens using SPL Token burn instruction
- Logs all events for transparency

### 4. Frontend (`/app`)
Next.js + React UI featuring:
- Token launch interface (zero-click, no fees)
- Token explorer/leaderboard
- Real-time buyback event feed
- Live bonding curve charts

## Key Features

### Zero-Fee Launch
```
Creator → Vanity Address → SPL Mint → Bonding Curve
         (no fees, instant)
```

### Automated Buyback & Burn
```
Trading Fees (5%)
    ├── Creator Fee (50%)   → Creator Wallet
    └── Buyback Allocation  → Buyback Vault PDA
                               │
                               │ Bot executes on schedule
                               ▼
                        Swap SOL → Tokens
                               │
                               ▼
                        Real SPL Burn 🔥
                        (↓ official supply)
```

### Vanity Address Guarantee
Every token gets a mint address ending in `...fomo`:
```
Example: ExmPL3Fomo11111111111111111111111111111fomo
         ↑ Standard base58 prefix     ↑ "fomo" suffix
```

## Setup & Development

### Prerequisites
- Rust 1.70+
- Solana CLI
- Node.js 18+
- Anchor 0.30+

### Building Programs

```bash
# Build launchpad program
cd programs/fomo-launchpad
anchor build

# Build token factory program
cd programs/fomo-token-factory
anchor build
```

### Running Tests

```bash
cd programs/fomo-launchpad
anchor test
```

### Starting Services

#### Vanity Grinder
```bash
cd vanity-grinder
cargo run -- --suffix fomo --pool-size 20 --threads 8 --server --port 3030
```

#### Buyback Bot
```bash
cd buyback-bot
npm install
cp .env.example .env
# Edit .env with your settings
npm start
```

#### Frontend
```bash
cd app
npm install
npm run dev
# Opens http://localhost:3000
```

## Tokenomics

| Parameter | Value | Notes |
|-----------|-------|-------|
| Launch Fee | **0%** | No creator cost |
| Dev Allocation | **Burned** | All supply destroyed at launch |
| Trading Fee | 2-5% | Configurable per token |
| Buyback % | 50% | Of trading fees → vault → buyback bot |
| Graduation Threshold | Configurable | Market cap target for AMM migration |

## Security Considerations

### Burn Mechanism
**CRITICAL**: Uses real SPL Token `burn` instruction, which:
- ✅ Decreases `mint.supply` on-chain
- ✅ Reduces official circulating supply
- ✅ NOT just a transfer to dead address
- ✅ Verifiable on-chain

Do NOT use dead address transfers—they do not reduce official supply and create mismatch between displayed vs. actual circulating supply.

### Program Upgrades
- [TODO] Establish upgrade authority policy
- [TODO] Timelock for critical upgrades
- [TODO] Community governance

### Buyback Bot
- [TODO] Key management best practices (vault-stored keys)
- [TODO] Slippage protection on swaps
- [TODO] Rate limiting to prevent excessive gas

### Checked Arithmetic
All math operations use checked variants to prevent overflow/underflow.

## File Structure

```
FOMO-v2/
├── programs/
│   ├── fomo-launchpad/           # Main bonding curve program
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── state.rs          # Account structures
│   │   │   ├── errors.rs         # Error codes
│   │   │   ├── events.rs         # Event definitions
│   │   │   ├── utils.rs          # Math & helpers
│   │   │   └── instructions/     # All instructions
│   │   └── Cargo.toml
│   │
│   └── fomo-token-factory/       # SPL token creation
│       ├── src/
│       │   ├── lib.rs
│       │   ├── state.rs
│       │   ├── errors.rs
│       │   └── instructions.rs
│       └── Cargo.toml
│
├── vanity-grinder/               # Vanity address generator
│   ├── src/main.rs
│   └── Cargo.toml
│
├── buyback-bot/                  # Automated buyback service
│   ├── src/index.ts
│   ├── package.json
│   └── .env.example
│
├── app/                          # Next.js frontend
│   ├── app/
│   │   ├── page.tsx
│   │   └── globals.css
│   ├── components/
│   │   ├── Layout.tsx
│   │   ├── LaunchFlow.tsx
│   │   ├── TokenExplorer.tsx
│   │   └── BuybackFeed.tsx
│   ├── package.json
│   ├── tsconfig.json
│   └── next.config.js
│
├── tests/                        # Integration tests
│   ├── fomo-launchpad.ts
│   └── fomo-token-factory.ts
│
├── docs/
│   ├── README.md                 # This file
│   ├── TOKENOMICS.md             # Detailed fee structure
│   ├── VANITY-ADDRESS.md         # Grinder architecture
│   └── SECURITY.md               # Audit notes & security
│
├── Cargo.toml                    # Workspace root
├── .gitignore
└── package.json                  # Root Node dependencies
```

## TODO / Future Work

- [ ] Implement full bonding curve math (current: simplified)
- [ ] Raydium/Meteora CPI for AMM graduation
- [ ] Metaplex Token Metadata integration
- [ ] Full test coverage (integration tests)
- [ ] Reentrancy guards (if applicable)
- [ ] Slippage protection on buyback swaps
- [ ] HTTP server for vanity grinder
- [ ] Express backend for API endpoints
- [ ] Event subscription/websocket updates
- [ ] Security audit before mainnet launch
- [ ] Governance/DAO for protocol parameters
- [ ] Multi-pool support
- [ ] Fee distribution dashboard
- [ ] Real-time leaderboard
- [ ] Advanced charting with TradingView

## Contributing

[TODO] Define contribution guidelines, PR review process.

## License

[TODO] Choose license (MIT, Apache-2.0, etc.)

## Community

- **Discord**: [TODO]
- **Twitter**: [TODO]
- **Docs**: [TODO]

---

**Disclaimer**: This is a learning/development project. Use at your own risk. Not audited. Do your own research before using with real funds.
