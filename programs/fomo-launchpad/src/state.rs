use anchor_lang::prelude::*;

/// Global curve configuration and state
#[account]
pub struct BondingCurve {
    /// Token mint address
    pub mint: Pubkey,
    /// Creator/authority
    pub creator: Pubkey,
    /// Token name
    pub token_name: String,
    /// Token symbol
    pub token_symbol: String,
    /// Total supply (immutable after initialization)
    pub initial_supply: u64,
    /// Current circulating supply (decreases via burns)
    pub current_supply: u64,
    /// Tokens sold via bonding curve (tracking only)
    pub tokens_sold: u64,
    /// Total SOL collected
    pub total_sol_collected: u64,
    /// Buy fee in basis points (0-10000)
    pub fee_percentage: u16,
    /// Percentage of fees routed to buyback vault (0-10000)
    pub buyback_percentage: u16,
    /// Graduation threshold in lamports
    pub graduation_threshold: u64,
    /// Whether the token has graduated to AMM
    pub has_graduated: bool,
    /// AMM pool address (if graduated)
    pub amm_pool: Option<Pubkey>,
    /// Buyback vault PDA
    pub buyback_vault: Pubkey,
    /// Total SOL burned via buyback
    pub total_buyback_sol_spent: u64,
    /// Total tokens burned
    pub total_tokens_burned: u64,
    /// Last buyback timestamp
    pub last_buyback_timestamp: i64,
    /// Curve launched timestamp
    pub created_at: i64,
    /// Bump seed for PDA
    pub bump: u8,
    /// Admin flag (for emergency functions)
    pub is_paused: bool,
}

impl BondingCurve {
    pub const MAX_SIZE: usize = 8 + // discriminator
        32 + // mint
        32 + // creator
        50 + // token_name (string overhead + 50 chars)
        20 + // token_symbol (string overhead + 20 chars)
        8 + // initial_supply
        8 + // current_supply
        8 + // tokens_sold
        8 + // total_sol_collected
        2 + // fee_percentage
        2 + // buyback_percentage
        8 + // graduation_threshold
        1 + // has_graduated
        33 + // Option<Pubkey>
        32 + // buyback_vault
        8 + // total_buyback_sol_spent
        8 + // total_tokens_burned
        8 + // last_buyback_timestamp
        8 + // created_at
        1 + // bump
        1; // is_paused
}

/// Tracks cumulative buy/sell activity (for analytics)
#[account]
pub struct TradeActivity {
    pub curve: Pubkey,
    pub total_trades: u64,
    pub total_buy_volume_sol: u64,
    pub total_sell_volume_sol: u64,
    pub total_fees_collected: u64,
    pub bump: u8,
}

impl TradeActivity {
    pub const MAX_SIZE: usize = 8 + 32 + 8 + 8 + 8 + 8 + 1;
}

/// Records individual buyback events for auditability
#[account]
pub struct BuybackEvent {
    pub curve: Pubkey,
    pub timestamp: i64,
    pub sol_spent: u64,
    pub tokens_acquired: u64,
    pub tokens_burned: u64,
    pub new_total_burned: u64,
}

impl BuybackEvent {
    pub const MAX_SIZE: usize = 8 + 32 + 8 + 8 + 8 + 8 + 8;
}
