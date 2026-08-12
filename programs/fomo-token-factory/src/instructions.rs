use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount};
use anchor_spl::associated_token::AssociatedToken;
use mpl_token_metadata::accounts::Metadata;
use mpl_token_metadata::instruction::create_metadata_accounts_v3;

use crate::state::*;
use crate::errors::*;

pub fn create_token(
    ctx: Context<CreateToken>,
    name: String,
    symbol: String,
    uri: String,
    decimals: u8,
    initial_supply: u64,
) -> Result<()> {
    require!(name.len() <= 50, TokenFactoryError::NameTooLong);
    require!(symbol.len() <= 20, TokenFactoryError::SymbolTooLong);
    require!(uri.len() <= 200, TokenFactoryError::UriTooLong);
    require!(decimals <= 9, TokenFactoryError::InvalidDecimals);

    // Store metadata
    let metadata = &mut ctx.accounts.metadata;
    metadata.mint = ctx.accounts.mint.key();
    metadata.creator = ctx.accounts.creator.key();
    metadata.name = name.clone();
    metadata.symbol = symbol.clone();
    metadata.uri = uri.clone();
    metadata.decimals = decimals;
    metadata.created_at = Clock::get()?.unix_timestamp;
    metadata.bump = ctx.bumps.metadata;

    // Create Metaplex metadata via CPI
    // TODO: Implement Metaplex metadata creation
    // This would involve calling the Metaplex Token Metadata program

    Ok(())
}

pub fn mint_to_creator(
    ctx: Context<MintToCreator>,
    amount: u64,
) -> Result<()> {
    require!(amount > 0, TokenFactoryError::MintCreationFailed);

    // Mint tokens to creator
    let cpi_accounts = MintTo {
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.creator_token_account.to_account_info(),
        authority: ctx.accounts.creator.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();

    token::mint_to(CpiContext::new(cpi_program, cpi_accounts), amount)?;

    Ok(())
}

pub fn update_token_metadata(
    ctx: Context<UpdateTokenMetadata>,
    name: Option<String>,
    symbol: Option<String>,
    uri: Option<String>,
) -> Result<()> {
    let metadata = &mut ctx.accounts.metadata;

    require!(
        ctx.accounts.creator.key() == metadata.creator,
        TokenFactoryError::Unauthorized
    );

    if let Some(new_name) = name {
        require!(new_name.len() <= 50, TokenFactoryError::NameTooLong);
        metadata.name = new_name;
    }

    if let Some(new_symbol) = symbol {
        require!(new_symbol.len() <= 20, TokenFactoryError::SymbolTooLong);
        metadata.symbol = new_symbol;
    }

    if let Some(new_uri) = uri {
        require!(new_uri.len() <= 200, TokenFactoryError::UriTooLong);
        metadata.uri = new_uri;
    }

    Ok(())
}

#[derive(Accounts)]
pub struct CreateToken<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(
        init,
        payer = creator,
        mint::decimals = 6,
        mint::authority = creator,
        mint::freeze_authority = creator,
    )]
    pub mint: Box<Account<'info, Mint>>,

    #[account(
        init,
        payer = creator,
        space = TokenMetadata::MAX_SIZE,
        seeds = [b"metadata", mint.key().as_ref()],
        bump,
    )]
    pub metadata: Box<Account<'info, TokenMetadata>>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct MintToCreator<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    #[account(mut)]
    pub mint: Box<Account<'info, Mint>>,

    #[account(mut)]
    pub creator_token_account: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct UpdateTokenMetadata<'info> {
    pub creator: Signer<'info>,

    #[account(mut)]
    pub metadata: Box<Account<'info, TokenMetadata>>,
}

pub mod mod_impl {
    use super::*;
}
