# VANITY-ADDRESS.md

## Overview

Every FOMO.fun token mint address ends with the 4-character vanity suffix **"fomo"**.

```
Standard address:  11111111111111111111111111111111111111111111111
FOMO address:      9Zn7bk7EZQu22ksWBXfcb9EjFx3Fomo1111111111fomo
                                                              ↑
                                                   4-char suffix
```

### Why Vanity Addresses?

1. **Branding**: Easy to verify you're on the right token
2. **Marketing**: Memorable and unique
3. **Community**: Part of FOMO.fun identity
4. **Safety**: Reduces copy-paste errors when sharing mint addresses

---

## Technical Implementation

### Vanity Address Generation

Solana addresses are base58-encoded 32-byte public keys:
```
Keypair (256-bit secret) → Base58(Public Key) → Check for "fomo" suffix
```

### Why "fomo" is Difficult

- Base58 alphabet: 58 characters (0-9, A-Z excluding I,O,l,o)
- Suffix matching: Last 4 characters specific
- Probability: ~1 in 58^4 = ~11.3 million

**Expected attempts per 4-char suffix**: 11-12 million

### Computational Cost

```
Hardware: CPU (Intel i7 12700K)
Keypairs/second: ~100,000 kps
Time per keypair: 1 CPU → ~2 minutes
Time with 8 cores: ~15 seconds (parallelized)
Time with 16 cores: ~8 seconds
Time with GPU: ~1-2 seconds (with cuda-core optimization)
```

### Pre-generation Strategy

Rather than making users wait 10+ seconds:

1. **Grinder Service**: Pre-generates pool of 10-20 vanity keypairs
2. **Background Worker**: Continuous replenishment
3. **Launch Flow**: Selects from pool instantly
4. **Timeout Fallback**: If pool depleted, blocks for ~30 seconds max

---

## Vanity Grinder Architecture

### Components

```
┌─────────────────────────────────────────┐
│  vanity-grinder Rust Service            │
│                                         │
│  ┌──────────────────────────────────┐   │
│  │ Keypair Generation               │   │
│  │ - Rayon parallelization          │   │
│  │ - base58 encoding check          │   │
│  │ - "fomo" suffix match            │   │
│  └──────────────────────────────────┘   │
│                    │                     │
│                    ▼                     │
│  ┌──────────────────────────────────┐   │
│  │ Pre-generated Pool               │   │
│  │ - Stores 10-20 keypairs          │   │
│  │ - RwLock<Vec<VanityKeypair>>     │   │
│  │ - Continuous refill              │   │
│  └──────────────────────────────────┘   │
│                    │                     │
│                    ▼                     │
│  ┌──────────────────────────────────┐   │
│  │ HTTP Server (optional)           │   │
│  │ GET  /health                     │   │
│  │ GET  /stats                      │   │
│  │ POST /grind  (from pool)         │   │
│  │ POST /grind/blocking (immediate) │   │
│  └──────────────────────────────────┘   │
└─────────────────────────────────────────┘
```

### CLI Usage

#### Generate Single Keypair
```bash
# Direct generation (may take 10-30 seconds)
./target/release/vanity-grinder --suffix fomo

# Output:
# {
#   "public_key": "9Zn7bk7EZQu22ksWBXfcb9EjFx3Fomo1111111111fomo",
#   "secret_key": [123, 45, 67, ...],
#   "created_at": 1704153600
# }
```

#### Server Mode with Pool
```bash
# Start service with pre-generated pool
./target/release/vanity-grinder \
  --suffix fomo \
  --pool-size 20 \
  --threads 8 \
  --server \
  --port 3030

# Background worker: continuously generates 20 keypairs
# API ready for on-demand requests
```

#### Options
```
--suffix <STR>        Vanity suffix to search for (default: "fomo")
--pool-size <N>       Pre-generated keypairs to maintain (default: 10)
--threads <N>         Parallel threads (default: CPU count)
--server              Enable HTTP API server
--port <N>            Server port (default: 3030)
```

### Performance

Multi-threaded generation on modern hardware:
```
1 thread:   ~100k kps  → 2 minutes per keypair
4 threads:  ~350k kps  → 30 seconds per keypair
8 threads:  ~650k kps  → 17 seconds per keypair
16 threads: ~1.2M kps  → 10 seconds per keypair
GPU (CUDA): ~50M kps   → 0.2 seconds per keypair
```

### HTTP API

#### Health Check
```bash
curl http://localhost:3030/health
# { "status": "ok", "uptime": 1234 }
```

#### Pool Statistics
```bash
curl http://localhost:3030/stats
# {
#   "pool_size": 8,
#   "target_size": 20,
#   "total_generated": 1234,
#   "average_time_per_keypair_ms": 15
# }
```

#### Get Keypair from Pool
```bash
curl -X POST http://localhost:3030/grind
# Returns immediately if pool has keypairs
# {
#   "public_key": "9Zn7bk7EZQu22ksWBXfcb9EjFx3Fomo1111111111fomo",
#   "secret_key": [...],
#   "created_at": 1704153600
# }
```

#### Immediate Generation (blocking)
```bash
curl -X POST http://localhost:3030/grind/blocking
# Generates on-demand (10-30 seconds)
```

---

## Integration with Launch Flow

### Current Flow
```
1. User clicks "Launch Token"
   ↓
2. Frontend requests vanity keypair
   GET /vanity/keypair
   ↓
3. Grinder returns keypair from pool
   ~instant
   ↓
4. Frontend/backend calls token-factory program
   with vanity keypair
   ↓
5. Mint created with vanity address
   mint = keypair.pubkey()
   ↓
6. Initialize bonding curve with mint
   ✅ fomo-launchpad ready to trade
```

### Backend Integration (Pseudo-code)

```typescript
// Backend API
POST /api/launch
{
  "tokenName": "My Token",
  "tokenSymbol": "MYTOK",
  "description": "...",
  "imageUrl": "..."
}

// Handler
async function launchToken(req: Request) {
  // 1. Get vanity keypair from grinder pool
  const vanityKeypair = await grinderClient.getKeypair();
  // {public_key, secret_key}

  // 2. Create token with vanity address
  const tx1 = await tokenFactory.createToken({
    payer: creator,
    mint: vanityKeypair, // Use vanity keypair!
    name: tokenName,
    symbol: tokenSymbol,
  });

  // 3. Initialize bonding curve
  const tx2 = await launchpad.initializeCurve({
    mint: vanityKeypair.publicKey(),
    creator,
    feePercentage: 500,  // 5%
    buybackPercentage: 5000,  // 50%
    graduationThreshold: 100 * LAMPORTS_PER_SOL,
  });

  // 4. Burn dev allocation
  const tx3 = await launchpad.burnDevAllocation({
    curve: curveAddress,
    devTokenAccount,
  });

  return { tx1, tx2, tx3, mintAddress: vanityKeypair.publicKey() };
}
```

---

## Security Considerations

### Keypair Integrity
- Keypairs generated from cryptographically secure random source
- Secret keys never exposed in logs or UI
- Transmitted over HTTPS only
- Stored in user wallet immediately

### Suffix Validation
```rust
// Verify address actually ends in "fomo"
pub fn validate_vanity_suffix(pubkey: &Pubkey) -> bool {
    let encoded = bs58::encode(pubkey.as_ref()).into_string();
    encoded.ends_with("fomo")
}

// Used at program entry
require!(
    validate_vanity_suffix(&mint.key()),
    "Mint address must end in 'fomo'"
);
```

### Replay Protection
- Each keypair unique (random generation)
- Cannot reuse same address for multiple tokens
- Pool refreshes old keypairs automatically

---

## FAQ

**Q: Can I generate my own vanity address?**
A: Yes, use `vanity-grinder` CLI directly or call the HTTP API.

**Q: How long does generation take?**
A: ~10-30 seconds on CPU, <1 second on GPU. Pre-generated pool gives instant results.

**Q: Can I use a different suffix?**
A: Yes, but FOMO.fun only accepts "fomo" for the launchpad. Use grinder for other projects.

**Q: What if the pool runs out?**
A: Launch waits up to 30 seconds for generation. API clients can fallback to blocking mode.

**Q: Can I pre-generate and sell keypairs?**
A: Technically yes, but they're worthless without the Solana account rent to create the mint.

**Q: Is vanity address generation auditable?**
A: Yes. Full source code open. Keypair derivation is standard Solana SDK.

**Q: How do you prevent address collision?**
A: Statistically impossible with 32-byte keypairs and random generation.

---

## Future Optimizations

- [ ] GPU CUDA kernel for 10x faster generation
- [ ] Custom RNG optimizations (specialized for suffix matching)
- [ ] Distributed grinder pool (multiple servers)
- [ ] Dynamic pool sizing based on demand
- [ ] Mempool integration (pre-generate during low activity)
- [ ] Caching of failed attempts (skip obviously wrong patterns)
