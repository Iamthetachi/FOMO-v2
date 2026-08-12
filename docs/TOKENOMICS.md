# TOKENOMICS.md

## Fee Structure

FOMO.fun implements a **zero-fee launch model** with optional trading fees and automated buyback-and-burn.

### Launch Phase
| Component | Cost | Details |
|-----------|------|---------|
| Creator Launch Fee | **0 SOL** | No upfront cost |
| Dev Allocation | **Burned** | 100% burned at launch via SPL Token burn |
| Vanity Address Generation | Absorbed | Pre-generated pool (user waits < 30 seconds) |
| Initial Mint | ~0.05 SOL | Standard Solana rent (creator pays) |

### Trading Phase

#### Buy Transaction Fee
```
5% trading fee (configurable 0-100%)
  ├── 50% → Buyback Vault PDA
  └── 50% → Creator Wallet
```

**Example**: User buys 1M tokens for 1 SOL
- Tokens minted: 1M
- Fee: 0.05 SOL (5%)
- Fee split:
  - Buyback: 0.025 SOL → vault
  - Creator: 0.025 SOL → wallet
- Net SOL to liquidity: 0.95 SOL

#### Sell Transaction Fee
Same 5% structure applies on exit:
```
User sells 1M tokens, receives 1 SOL
- Fee: 0.05 SOL (5%)
- User receives: 0.95 SOL
- Fees split same as buy
```

### Buyback & Burn Phase

**Frequency**: Configurable (default: every 24 hours)

**Trigger**: Either time-based or balance-based threshold
```
IF (time_since_last_buyback > 24h) OR (vault_balance >= threshold)
  THEN execute_buyback()
```

**Execution**:
1. Bot monitors buyback vault PDA
2. When triggered, swaps SOL → tokens on AMM
3. Burns acquired tokens using SPL Token `burn` instruction
4. Reduces official `mint.supply` on-chain

**Allocation Example**:
- Buyback Vault: 10 SOL accumulated
- Swap 10 SOL for ~10M tokens (at current price)
- Burn 10M tokens
- Mint supply decreases by 10M
- Event logged on-chain

---

## Developer Allocation Policy

**CRITICAL: Zero Dev Allocation**

Traditional launch mechanics:
```
❌ Total Supply: 1B tokens
   ├── 70% → Liquidity/Bonding Curve
   ├── 20% → Dev Wallet (LOCK FOR 6 MONTHS)
   └── 10% → Team
```

FOMO.fun approach:
```
✅ Total Supply: 1B tokens
   ├── 100% → Available for sale on curve
   ├── Dev tokens → BURNED immediately (SPL burn, not dead address)
   └── Team → Must participate in curve like everyone else
```

### Why Burn Dev Tokens?

1. **Removes rug-pull risk**: Devs can't dump their allocation
2. **Fair launch**: Everyone starts fresh
3. **Incentive alignment**: Devs profit only if community succeeds
4. **Regulatory clarity**: No "securities" held by insiders

### Burn Mechanism

**MUST use SPL Token `burn` instruction**:
```rust
// ✅ CORRECT: Reduces official mint.supply
token::burn(ctx, amount)?;  // mint.supply decreases

// ❌ WRONG: Just moves to dead address (doesn't reduce supply)
token::transfer(ctx, INCINERATOR_ADDRESS, amount)?;
// ^^ This leaves mint.supply unchanged!
```

**Why this matters**:
- Official supply: 1B - 100M = 900M
- Displayed supply: 900M
- If using transfer to dead address:
  - Official supply: 1B (unchanged)
  - Displayed supply: 900M (derived from holders)
  - **Mismatch = user confusion and regulatory risk**

---

## Graduation & Liquidity

### Bonding Curve Phase
- Price increases as tokens sell out
- No slippage for small trades
- Direct creator ↔ token flow

### Graduation Threshold
Configurable per token:
- Default: 100 SOL market cap
- Minimum: 10 SOL
- Maximum: 1000 SOL

### AMM Migration
Once threshold reached:
1. Curve state locked (no more buys/sells on curve)
2. CPI call to Raydium/Meteora to create pool
3. Liquidity transferred to AMM
4. LP tokens optionally locked
5. Token now tradeable on standard DEXes

---

## Buyback Parameters

### Fee Routing
```yaml
buy_fee_percentage: 500  # 5% (basis points)
buyback_percentage: 5000 # 50% of fees to buyback vault
creator_percentage: 5000 # 50% of fees to creator
```

### Buyback Vault
- **Type**: Token Account (PDA)
- **Owner**: Curve PDA (program-controlled)
- **Authority**: Bot keypair
- **Liquidity**: Accumulates SOL from fee splits

### Execution Policy
```
Min Buyback Threshold: 1 SOL (configurable)
Max Buyback Interval: 24 hours
Swap Slippage: 5% (configurable)

SCHEDULE:
- Every 24 hours check vault balance
- If >= 1 SOL, execute buyback
- Verify burn on-chain
- Log event with amount, timestamp, tx
```

---

## Economic Model

### Incentives

**For Creators**:
- No launch fees → lower barrier to entry
- 50% of trading fees → revenue stream if community grows
- Vanity address → marketing edge (easy to remember)

**For Community**:
- Early buyers benefit from price appreciation
- Automated buyback reduces supply → price support
- Transparent fee structure

**For Protocol**:
- Protocol fee: None (TODO: add governance fee if needed)
- Sustainability: Can take % of buyback vault if desired

### Deflationary Mechanics

Every buyback burns tokens, reducing supply:
```
Initial Supply: 1B
After 100 buybacks of ~100k tokens each: 990M
Effect: 1% supply reduction = price appreciation
```

Compounding effect:
- More trading → more fees → more buybacks
- More buybacks → less supply → higher prices
- Higher prices → more trading volume
- Virtuous cycle

---

## Parameter Adjustments

### Creator Can Adjust
- `fee_percentage`: Buy/sell fee (0-10000 basis points)
- `buyback_percentage`: Portion to buyback (0-10000 basis points)

### Cannot Change
- Launch fee (locked at 0)
- Dev allocation (burned at creation)
- Graduation threshold (set at init)
- Mint properties (frozen after init)

### Governance (Future)
Once mainnet live, propose DAO:
- Protocol fee
- Minimum/maximum trading fees
- Buyback cadence
- Default graduation thresholds

---

## Fee Collection Example

### Scenario
- Initial supply: 1B tokens
- Creator sets: 5% fee, 50% buyback split
- Price on curve: 1 token = 0.000001 SOL

### Trade 1: Buy
- User: "I'll spend 10 SOL"
- Fee collected: 0.5 SOL
- Buyback vault: +0.25 SOL
- Creator: +0.25 SOL
- User receives: ~10M tokens

### Trade 2: Sell
- User: "I'll sell 5M tokens"
- Price: ~0.5 SOL return
- Fee: 0.025 SOL
- Buyback vault: +0.0125 SOL
- Creator: +0.0125 SOL
- User receives: 0.475 SOL

### Buyback Trigger (after 100+ trades)
- Vault: 2.5 SOL
- Bot swaps 2.5 SOL → 2.5M tokens
- Calls `buyback_and_burn`
- Tokens burned via SPL burn
- Mint supply: 1B → 997.5M

---

## Transparency & Auditability

All key events logged on-chain:
```
✓ Token launched (creator, name, symbol, fee %)
✓ Dev allocation burned (amount, tx)
✓ Each buy (buyer, amount, fee)
✓ Each sell (seller, amount, fee)
✓ Each buyback (SOL spent, tokens acquired, tokens burned)
✓ Graduation to AMM (pool address)
```

Verification:
```bash
# Check mint supply decreased
solana account <MINT> | grep supply

# Check curve state
solana account <CURVE_PDA> | grep total_tokens_burned

# Check vault balance
solana account <VAULT_PDA> | grep lamports
```

---

## FAQ

**Q: Can dev/founder allocations be hidden?**
A: No. All tokens burned at launch via on-chain burn instruction.

**Q: Why not transfer to dead address?**
A: Because that doesn't reduce official supply. Burn instruction decreases `mint.supply`.

**Q: Can buyback be paused?**
A: Yes, via `update_curve_params`. But transparency logs all pauses.

**Q: How is buyback amount determined?**
A: Based on vault balance at execution time. No fixed schedule.

**Q: Can creator rug-pull after graduation?**
A: No more than standard AMM. Buyback continues reducing supply.

**Q: Do I need to hold tokens to get buyback benefits?**
A: Yes. Buyback reduces supply → increases value for all holders.
