use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount};
use anchor_spl::associated_token::AssociatedToken;
use crate::state::*;
use crate::errors::FomoError;
use crate::events::*;

pub fn initialize_curve(
    ctx: Context<InitializeCurve>,
    creator: Pubkey,
    token_name: String,
    token_symbol: String,
    initial_supply: u64,
    fee_percentage: u16,
    buyback_percentage: u16,
    graduation_threshold: u64,
) -> Result<()> {
    // Validate inputs
    require!(
        token_name.len() <= 50,
        FomoError::TokenNameTooLong
    );
    require!(
        token_symbol.len() <= 20,
        FomoError::TokenSymbolTooLong
    );
    require!(
        fee_percentage <= 10_000,
        FomoError::InvalidFeePercentage
    );
    require!(
        buyback_percentage <= 10_000,
        FomoError::InvalidBuybackPercentage
    );

    // Initialize the bonding curve state
    let curve = &mut ctx.accounts.curve;
    curve.mint = ctx.accounts.mint.key();
    curve.creator = creator;
    curve.token_name = token_name;
    curve.token_symbol = token_symbol;
    curve.initial_supply = initial_supply;
    curve.current_supply = initial_supply;
    curve.tokens_sold = 0;
    curve.total_sol_collected = 0;
    curve.fee_percentage = fee_percentage;
    curve.buyback_percentage = buyback_percentage;
    curve.graduation_threshold = graduation_threshold;
    curve.has_graduated = false;
    curve.amm_pool = None;
    curve.buyback_vault = ctx.accounts.buyback_vault.key();
    curve.total_buyback_sol_spent = 0;
    curve.total_tokens_burned = 0;
    curve.last_buyback_timestamp = Clock::get()?.unix_timestamp;
    curve.created_at = Clock::get()?.unix_timestamp;
    curve.bump = ctx.bumps.curve;
    curve.is_paused = false;

    // Initialize trade activity tracker
    let activity = &mut ctx.accounts.activity;
    activity.curve = curve.key();
    activity.total_trades = 0;
    activity.total_buy_volume_sol = 0;
    activity.total_sell_volume_sol = 0;
    activity.total_fees_collected = 0;
    activity.bump = ctx.bumps.activity;

    // Emit event
    emit!(CurveInitialized {
        mint: ctx.accounts.mint.key(),
        creator,
        token_name: curve.token_name.clone(),
        token_symbol: curve.token_symbol.clone(),
        initial_supply,
        timestamp: curve.created_at,
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(
    creator: Pubkey,
    token_name: String,
    token_symbol: String,
    initial_supply: u64,
    fee_percentage: u16,
    buyback_percentage: u16,
    graduation_threshold: u64,
)]
pub struct InitializeCurve<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    pub creator: AccountInfo<'info>,

    #[account(
        init,
        payer = payer,
        mint::decimals = 6,
        mint::authority = curve,
        mint::freeze_authority = curve,
    )]
    pub mint: Box<Account<'info, Mint>>,

    #[account(
        init,
        payer = payer,
        space = BondingCurve::MAX_SIZE,
        seeds = [b"curve", mint.key().as_ref()],
        bump,
    )]
    pub curve: Box<Account<'info, BondingCurve>>,

    #[account(
        init,
        payer = payer,
        space = TradeActivity::MAX_SIZE,
        seeds = [b"activity", mint.key().as_ref()],
        bump,
    )]
    pub activity: Box<Account<'info, TradeActivity>>,

    /// Buyback vault (token account for SOL after swaps)
    /// PDA that holds SOL to be used for buybacks
    #[account(
        init,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = curve,
    )]
    pub buyback_vault: Box<Account<'info, TokenAccount>>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
}
