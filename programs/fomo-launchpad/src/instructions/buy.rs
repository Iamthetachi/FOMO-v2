use anchor_lang::prelude::*;
use anchor_spl::token::{self, MintTo, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::errors::FomoError;
use crate::events::*;
use crate::utils::BondingCurveMath;

pub fn buy(
    ctx: Context<Buy>,
    amount_in_lamports: u64,
    min_tokens_out: u64,
) -> Result<()> {
    let curve = &mut ctx.accounts.curve;

    require!(!curve.is_paused, FomoError::CurvePaused);
    require!(amount_in_lamports > 0, FomoError::InsufficientInput);

    // Calculate tokens to mint based on bonding curve formula
    // TODO: Implement proper bonding curve calculation
    // For now, use a simplified version: tokens = sol_amount / base_price_per_1m * 1_000_000
    let base_price_per_1m = 1000; // 1000 lamports per 1M tokens
    let tokens_out = amount_in_lamports
        .checked_mul(1_000_000)
        .ok_or(FomoError::MathOverflow)?
        .checked_div(base_price_per_1m)
        .ok_or(FomoError::MathOverflow)?;

    require!(tokens_out >= min_tokens_out, FomoError::SlippageExceeded);

    // Calculate fees
    let fee_amount = BondingCurveMath::apply_fee(amount_in_lamports, curve.fee_percentage)?;
    let buyback_amount = BondingCurveMath::calculate_buyback_portion(fee_amount, curve.buyback_percentage)?;
    let creator_amount = fee_amount
        .checked_sub(buyback_amount)
        .ok_or(FomoError::MathOverflow)?;

    // Transfer SOL from buyer to creator wallet (or fee wallet)
    // TODO: Route creator_amount to fee recipient, buyback_amount to buyback vault
    let creator_transfer = CpiContext::new(
        ctx.accounts.system_program.to_account_info(),
        anchor_lang::system_program::Transfer {
            from: ctx.accounts.buyer.to_account_info(),
            to: ctx.accounts.creator_wallet.to_account_info(),
        },
    );
    anchor_lang::system_program::transfer(creator_transfer, creator_amount)?;

    // Transfer net SOL amount (amount_in - fee) stays in program or goes to liquidity pool
    // TODO: Implement liquidity pool logic

    // Mint tokens to buyer
    let cpi_accounts = MintTo {
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.buyer_token_account.to_account_info(),
        authority: curve.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();

    let seeds = &[
        b"curve",
        ctx.accounts.mint.key().as_ref(),
        &[curve.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    token::mint_to(
        CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds),
        tokens_out,
    )?;

    // Update curve state
    curve.tokens_sold = curve
        .tokens_sold
        .checked_add(tokens_out)
        .ok_or(FomoError::MathOverflow)?;
    curve.total_sol_collected = curve
        .total_sol_collected
        .checked_add(amount_in_lamports)
        .ok_or(FomoError::MathOverflow)?;

    // Update activity tracker
    let activity = &mut ctx.accounts.activity;
    activity.total_trades = activity
        .total_trades
        .checked_add(1)
        .ok_or(FomoError::MathOverflow)?;
    activity.total_buy_volume_sol = activity
        .total_buy_volume_sol
        .checked_add(amount_in_lamports)
        .ok_or(FomoError::MathOverflow)?;
    activity.total_fees_collected = activity
        .total_fees_collected
        .checked_add(fee_amount)
        .ok_or(FomoError::MathOverflow)?;

    // Emit event
    emit!(TokenBought {
        mint: ctx.accounts.mint.key(),
        buyer: ctx.accounts.buyer.key(),
        sol_in: amount_in_lamports,
        tokens_out,
        fee_collected: fee_amount,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct Buy<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,

    #[account(mut)]
    pub curve: Box<Account<'info, BondingCurve>>,

    #[account(mut)]
    pub activity: Box<Account<'info, TradeActivity>>,

    #[account(mut)]
    pub mint: Box<Account<'info, anchor_spl::token::Mint>>,

    /// Buyer's token account to receive tokens
    #[account(mut)]
    pub buyer_token_account: Box<Account<'info, TokenAccount>>,

    /// Creator/fee wallet
    pub creator_wallet: AccountInfo<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}
