use anchor_lang::prelude::*;

declare_id!("TokenFcty11111111111111111111111111111111");

pub mod instructions;
pub mod errors;
pub mod state;

pub use instructions::*;

#[program]
pub mod fomo_token_factory {
    use super::*;

    /// Create a new SPL token with metadata
    /// Optionally integrates with vanity address grinder
    pub fn create_token(
        ctx: Context<CreateToken>,
        name: String,
        symbol: String,
        uri: String,
        decimals: u8,
        initial_supply: u64,
    ) -> Result<()> {
        instructions::create_token(ctx, name, symbol, uri, decimals, initial_supply)
    }

    /// Mint initial supply to creator
    pub fn mint_to_creator(
        ctx: Context<MintToCreator>,
        amount: u64,
    ) -> Result<()> {
        instructions::mint_to_creator(ctx, amount)
    }

    /// Update token metadata
    pub fn update_token_metadata(
        ctx: Context<UpdateTokenMetadata>,
        name: Option<String>,
        symbol: Option<String>,
        uri: Option<String>,
    ) -> Result<()> {
        instructions::update_token_metadata(ctx, name, symbol, uri)
    }
}
