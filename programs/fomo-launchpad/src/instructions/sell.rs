use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::errors::FomoError;
use crate::events::*;
use crate::utils::BondingCurveMath;

pub fn sell(
    ctx: Context<Sell>,
    tokens_in: u64,
    min_lamports_out: u64,
) -> Result<()> {
    let curve = &mut ctx.accounts.curve;

    require!(!curve.is_paused, FomoError::CurvePaused);
    require!(tokens_in > 0, FomoError::InsufficientInput);
    require!(
        ctx.accounts.seller_token_account.amount >= tokens_in,
        FomoError::InsufficientInput
    );

    // Calculate SOL to return based on bonding curve formula
    // TODO: Implement proper bonding curve calculation
    let base_price_per_1m = 1000;
    let sol_out = tokens_in
        .checked_mul(base_price_per_1m)
        .ok_or(FomoError::MathOverflow)?
        .checked_div(1_000_000)
        .ok_or(FomoError::MathOverflow)?;

    require!(sol_out >= min_lamports_out, FomoError::SlippageExceeded);

    // Calculate fees
    let fee_amount = BondingCurveMath::apply_fee(sol_out, curve.fee_percentage)?;
    let buyback_amount = BondingCurveMath::calculate_buyback_portion(fee_amount, curve.buyback_percentage)?;
    let sol_to_seller = sol_out
        .checked_sub(fee_amount)
        .ok_or(FomoError::MathOverflow)?;

    // Burn the tokens from seller
    let cpi_accounts = Burn {
        mint: ctx.accounts.mint.to_account_info(),
        from: ctx.accounts.seller_token_account.to_account_info(),
        authority: ctx.accounts.seller.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();

    token::burn(CpiContext::new(cpi_program, cpi_accounts), tokens_in)?;

    // Update curve state
    curve.tokens_sold = curve
        .tokens_sold
        .checked_sub(tokens_in)
        .ok_or(FomoError::MathOverflow)?;
    curve.current_supply = curve
        .current_supply
        .checked_add(tokens_in)
        .ok_or(FomoError::MathOverflow)?; // Supply increases if tokens were burned on sell
    
    // TODO: Implement SOL transfer to seller
    // For now, transfer is stubbed

    // Update activity tracker
    let activity = &mut ctx.accounts.activity;
    activity.total_trades = activity
        .total_trades
        .checked_add(1)
        .ok_or(FomoError::MathOverflow)?;
    activity.total_sell_volume_sol = activity
        .total_sell_volume_sol
        .checked_add(sol_out)
        .ok_or(FomoError::MathOverflow)?;
    activity.total_fees_collected = activity
        .total_fees_collected
        .checked_add(fee_amount)
        .ok_or(FomoError::MathOverflow)?;

    // Emit event
    emit!(TokenSold {
        mint: ctx.accounts.mint.key(),
        seller: ctx.accounts.seller.key(),
        tokens_in,
        sol_out,
        fee_collected: fee_amount,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct Sell<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,

    #[account(mut)]
    pub curve: Box<Account<'info, BondingCurve>>,

    #[account(mut)]
    pub activity: Box<Account<'info, TradeActivity>>,

    #[account(mut)]
    pub mint: Box<Account<'info, anchor_spl::token::Mint>>,

    /// Seller's token account
    #[account(mut)]
    pub seller_token_account: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}
