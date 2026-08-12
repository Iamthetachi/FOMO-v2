# SECURITY.md

## Burn Instruction: Critical Implementation Detail

### CONTEXT: Why This Matters

One of the most common mistakes in token launches is confusing **supply reduction** with **account transfer**.

**Problem**: If you transfer tokens to a "dead address" (like Solana's incinerator), the tokens disappear from circulation, but the official `mint.supply` remains unchanged.

```
mint.supply: 1,000,000,000  (UNCHANGED)
User account: 1,000,000,000 - 100,000,000 = 900,000,000
Displayed supply: 900,000,000
↑ MISMATCH! Users see 900M but official supply is still 1B
```

This creates:
1. **Trust issues**: "The supply changed on-chain but Etherscan shows something else?"
2. **Regulatory risk**: Misleading supply figures = fraud in some jurisdictions
3. **Integration issues**: DEXes that query `mint.supply` see wrong number

---

## Correct Approach: SPL Token Burn Instruction

### What We Use

```rust
// In fomo-launchpad programs/fomo-launchpad/src/instructions/burn_dev_allocation.rs

let cpi_accounts = Burn {
    mint: ctx.accounts.mint.to_account_info(),
    from: ctx.accounts.dev_token_account.to_account_info(),
    authority: ctx.accounts.curve.to_account_info(),
};
let cpi_program = ctx.accounts.token_program.to_account_info();

token::burn(
    CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds),
    burn_amount,
)?;
```

### What This Does

1. Removes tokens from `dev_token_account`
2. **Decreases** `mint.supply` by the same amount
3. Emits `Burn` event on-chain
4. Verifiable via `solana account <MINT>`

**Result**:
```
mint.supply: 1,000,000,000 → 900,000,000 ✅
User account: matches supply ✅
On-chain truth: supply is 900M ✅
```

---

## Audit Checklist

### Burn Mechanism Verification

- [ ] **Code Review**: Every burn call uses `token::burn()`, not `token::transfer()`
- [ ] **Test Coverage**: Verify on-chain supply decreases
  ```rust
  // Check mint supply before and after
  let mint_before = mint_account.supply;
  execute_burn(burn_amount);
  let mint_after = mint_account.supply;
  assert_eq!(mint_after, mint_before - burn_amount);
  ```
- [ ] **Mainnet Test**: Deploy to testnet, verify Solscan shows correct supply
- [ ] **Monitoring**: Log all burn events with amounts
- [ ] **Emergency Process**: Document what to do if wrong amount burned

### Access Control

- [ ] **Mint Authority**: Only curve PDA can mint/freeze
  ```rust
  mint_authority: curve (PDA)
  freeze_authority: curve (PDA)
  ```
- [ ] **Buyback Vault Authority**: Only buyback bot + curve can access
- [ ] **Creator Authority**: Can only update curve parameters (not mint/freeze)

### Reentrancy Guards

- [ ] **Buy instruction**: No recursive calls to itself
- [ ] **Sell instruction**: No state changes after CPI calls
- [ ] **Buyback instruction**: Atomic transaction, no callbacks

### Slippage Protection

- [ ] **Buy**: `min_tokens_out` parameter enforced
- [ ] **Sell**: `min_lamports_out` parameter enforced
- [ ] **Buyback**: Bot checks exchange rate before signing

### Math Overflow

- [ ] **All arithmetic**: Checked operations (`.checked_add()`, etc.)
- [ ] **Large numbers**: u64 adequate for all scenarios (max ~9.2 * 10^18)
- [ ] **Fee calculations**: Validated with test vectors

---

## Program Upgrade Authority

### Current Policy (TODO: Establish Before Mainnet)

```yaml
Fomo-launchpad Program:
  upgrade_authority: multisig (TODO: 3 of 5)
  upgrade_authority_signer_addresses:
    - TODO
    - TODO
    - TODO
    - TODO
    - TODO

Fomo-token-factory Program:
  upgrade_authority: multisig (TODO: 3 of 5)
  upgrade_authority_signer_addresses:
    - TODO
    - TODO
    - TODO
    - TODO
    - TODO

Recommendation:
  - Never transfer to single user
  - Use Timelock wrapper (e.g., Metaplex's DAO plugin)
  - Require 48-hour delay before execution
  - Publicly announce any upgrades
```

### Immutable vs. Upgradeable

**Consideration**: Should programs be **immutable** on mainnet?

Pros:
- Maximum security (no upgrade risk)
- Community trust
- No upgrade exploits

Cons:
- Cannot fix bugs
- Cannot add features
- Forced hard fork if critical issue

**Recommendation**: Keep upgradeable but with timelock + governance.

---

## Buyback Bot Key Management

### Secure Deployment

```bash
# NEVER:
export PRIVATE_KEY="xxx"  # Don't put in shell history
git add .env              # Don't commit secrets
ssh bot@server "run bot"  # Don't use SSH

# DO:
# 1. Generate keypair on secure machine
solana-keygen new --outfile bot-keypair.json

# 2. Store in vault (AWS Secrets Manager, HashiCorp Vault, etc.)
# 3. Deploy bot with minimal permissions
```

### Keypair Permissions

```bash
# Bot should ONLY be able to:
# - Read curve state
# - Read mint supply
# - Call buyback_and_burn instruction
# - Create BuybackEvent records

# Bot should NOT be able to:
# - Upgrade programs
# - Modify curve parameters
# - Mint new tokens
# - Freeze/transfer tokens
```

### Rate Limiting

```rust
// Prevent bot from spending too much SOL too fast
MAX_SOL_PER_BUYBACK: 10 SOL
MAX_BUYBACKS_PER_DAY: 24
MAX_SLIPPAGE: 5% (basis points)

// Check before execution:
require!(
    swap_amount <= MAX_SOL_PER_BUYBACK,
    "Swap amount exceeds limit"
);
require!(
    slippage <= MAX_SLIPPAGE,
    "Slippage exceeds tolerance"
);
```

---

## Front-Running & Sandwich Attacks

### Risk: Buyback Bot Predictability

Bot executes on fixed schedule → MEV bots detect and sandwich.

```
Honest bot: "At block X, I'll buy 10 SOL of FOMO"
MEV bot: "I'll buy right before, sell right after"
Result: Bot pays higher price
```

### Mitigation

1. **Variable Timing**: Random delay (±4 hours) within 24h window
2. **Private Pool**: Use MEV-resistant pool (Jito, Marinade, etc.)
3. **MEV Splitting**: Outsource to MEV relay service
4. **Large Slippage Buffer**: Accept 5-10% slippage vs. 0.1% normal
5. **Minimum Size**: Only buy in 1+ SOL increments

```rust
// In buyback bot
async fn execute_buyback() {
  // Add random jitter to schedule
  let delay_minutes = random(0, 1440); // 0-24 hours
  sleep(delay_minutes).await;

  // Check slippage tolerance
  let quote = get_swap_quote(sol_amount).await;
  require!(
    quote.price_impact <= 5_percent,
    "Slippage too high, skip this round"
  );

  // Execute
  execute_buyback_and_burn().await;
}
```

---

## Known Limitations & TODOs

### Math Model
- [ ] Implement realistic bonding curve math
- [ ] Test edge cases (very small/large trades)
- [ ] Verify curve never becomes negative

### Metaplex Integration
- [ ] Actually create metadata on Metaplex (currently stubbed)
- [ ] Verify image uploads to IPFS
- [ ] Handle metadata updates

### AMM Graduation
- [ ] Implement Raydium CPI integration
- [ ] Test pool creation and liquidity transfer
- [ ] Verify LP token handling

### HTTP Server
- [ ] Implement vanity grinder HTTP API
- [ ] Add authentication/rate limiting
- [ ] Setup HTTPS with certs

### Testing
- [ ] 100% code coverage for critical paths
- [ ] Fuzz testing for math functions
- [ ] Formal verification of burn mechanism
- [ ] Integration tests on testnet

---

## External Audit Recommendations

Before mainnet launch, commission an audit from:
- [ ] **Oak Security** (Solana specialist)
- [ ] **Soteria** (automated Solana audit)
- [ ] **Halborn** (Solana & DeFi expert)

### Audit Scope

```
1. Bonding curve math correctness
2. Burn instruction implementation
3. Reentrancy analysis
4. Overflow/underflow tests
5. Access control verification
6. Fee collection accuracy
7. Buyback vault security
8. Graduation mechanism
9. PDA seed validation
10. Event emission correctness
```

### Post-Audit Fixes

- [ ] Address all critical findings
- [ ] Fix high-risk issues (re-test)
- [ ] Document low-risk findings
- [ ] Public audit report before mainnet

---

## Mainnet Readiness Checklist

- [ ] All tests pass (coverage > 90%)
- [ ] Audit completed and issues resolved
- [ ] Program upgrade authority established (multisig)
- [ ] Timelock wrapper deployed
- [ ] Bot deployment secured (vault-stored keys)
- [ ] Monitoring dashboards live (supply, fees, buybacks)
- [ ] Emergency pause mechanism tested
- [ ] Burn instruction verified on testnet
- [ ] Frontend hardened against XSS/CSRF
- [ ] API rate limiting in place
- [ ] Documentation reviewed by auditor
- [ ] Discord/Twitter ready for launch announcement
- [ ] Gradual rollout plan (testnet → devnet → mainnet)

---

## Incident Response

### Critical Bug Discovered

1. **Pause**: Call `update_curve_params` to set `is_paused = true`
2. **Investigate**: Root cause analysis
3. **Fix**: Deploy fixed code via timelock
4. **Test**: Verify on testnet before mainnet
5. **Communicate**: Post-mortem blog post
6. **Resume**: Unpause curve

### Burn Verification Failed

```bash
# Check mint supply
solana account <MINT> | grep supply

# Check curve state
solana account <CURVE_PDA> | grep total_tokens_burned

# If mismatch:
# 1. Stop buyback bot
# 2. Investigate bot logs
# 3. Manual reburn if needed
# 4. Public announcement
```

---

## Contact & Reporting

**Security Issues**: Do NOT post publicly. Email: [TODO]

**Bounty Program**: [TODO]

**Responsible Disclosure**: 90-day fix window before public disclosure.

---

## References

- [Solana Security Best Practices](https://docs.solana.com/developers/guides/security-best-practices)
- [Anchor Book: Security](https://book.anchor-lang.com/security/)
- [SPL Token Burn Instruction](https://docs.rs/spl-token/latest/spl_token/instruction/enum.TokenInstruction.html#variant.Burn)
- [MEV on Solana](https://jito.network/)
