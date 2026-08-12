use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, MintTo, Transfer};
use spl_token::instruction::AuthorityType;

declare_id!("FomoZzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz");

pub mod state;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod utils;

pub use state::*;
pub use errors::*;
pub use events::*;
pub use instructions::*;

#[program]
pub mod fomo_launchpad {
    use super::*;

    /// Initialize a bonding curve for a new token
    pub fn initialize_curve(
        ctx: Context<InitializeCurve>,
        creator: Pubkey,
        token_name: String,
        token_symbol: String,
        initial_supply: u64,
        fee_percentage: u16, // basis points (0-10000)
        buyback_percentage: u16, // basis points (0-10000)
        graduation_threshold: u64, // in lamports
    ) -> Result<()> {
        instructions::initialize_curve(
            ctx,
            creator,
            token_name,
            token_symbol,
            initial_supply,
            fee_percentage,
            buyback_percentage,
            graduation_threshold,
        )
    }

    /// Burn the dev allocation immediately after mint creation
    pub fn burn_dev_allocation(ctx: Context<BurnDevAllocation>) -> Result<()> {
        instructions::burn_dev_allocation(ctx)
    }

    /// Execute a buy on the bonding curve
    pub fn buy(
        ctx: Context<Buy>,
        amount_in_lamports: u64,
        min_tokens_out: u64,
    ) -> Result<()> {
        instructions::buy(ctx, amount_in_lamports, min_tokens_out)
    }

    /// Execute a sell on the bonding curve
    pub fn sell(
        ctx: Context<Sell>,
        tokens_in: u64,
        min_lamports_out: u64,
    ) -> Result<()> {
        instructions::sell(ctx, tokens_in, min_lamports_out)
    }

    /// Graduate token to AMM once threshold is reached
    pub fn graduate_to_amm(ctx: Context<GraduateToAmm>) -> Result<()> {
        instructions::graduate_to_amm(ctx)
    }

    /// Execute a buyback and burn (called by bot)
    pub fn buyback_and_burn(
        ctx: Context<BuybackAndBurn>,
        swap_amount_lamports: u64,
        min_tokens: u64,
    ) -> Result<()> {
        instructions::buyback_and_burn(ctx, swap_amount_lamports, min_tokens)
    }

    /// Update curve parameters (admin only)
    pub fn update_curve_params(
        ctx: Context<UpdateCurveParams>,
        fee_percentage: Option<u16>,
        buyback_percentage: Option<u16>,
    ) -> Result<()> {
        instructions::update_curve_params(ctx, fee_percentage, buyback_percentage)
    }
}
