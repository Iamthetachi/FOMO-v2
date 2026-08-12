use anchor_lang::prelude::*;

#[event]
pub struct CurveInitialized {
    pub mint: Pubkey,
    pub creator: Pubkey,
    pub token_name: String,
    pub token_symbol: String,
    pub initial_supply: u64,
    pub timestamp: i64,
}

#[event]
pub struct DevAllocationBurned {
    pub mint: Pubkey,
    pub burn_amount: u64,
    pub timestamp: i64,
}

#[event]
pub struct TokenBought {
    pub mint: Pubkey,
    pub buyer: Pubkey,
    pub sol_in: u64,
    pub tokens_out: u64,
    pub fee_collected: u64,
    pub timestamp: i64,
}

#[event]
pub struct TokenSold {
    pub mint: Pubkey,
    pub seller: Pubkey,
    pub tokens_in: u64,
    pub sol_out: u64,
    pub fee_collected: u64,
    pub timestamp: i64,
}

#[event]
pub struct CurveGraduated {
    pub mint: Pubkey,
    pub amm_pool: Pubkey,
    pub migration_timestamp: i64,
}

#[event]
pub struct BuybackExecuted {
    pub mint: Pubkey,
    pub sol_spent: u64,
    pub tokens_acquired: u64,
    pub tokens_burned: u64,
    pub new_total_burned: u64,
    pub timestamp: i64,
}

#[event]
pub struct SupplyReduction {
    pub mint: Pubkey,
    pub amount_burned: u64,
    pub total_burned: u64,
    pub new_supply: u64,
    pub timestamp: i64,
}

#[event]
pub struct CurveParametersUpdated {
    pub mint: Pubkey,
    pub fee_percentage: Option<u16>,
    pub buyback_percentage: Option<u16>,
    pub timestamp: i64,
}
