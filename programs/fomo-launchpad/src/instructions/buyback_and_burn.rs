use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::errors::FomoError;
use crate::events::*;

pub fn buyback_and_burn(
    ctx: Context<BuybackAndBurn>,
    swap_amount_lamports: u64,
    min_tokens: u64,
) -> Result<()> {
    let curve = &mut ctx.accounts.curve;

    require!(swap_amount_lamports > 0, FomoError::InsufficientInput);

    // TODO: Implement AMM swap logic via CPI to acquire tokens
    // For now, use a simplified mock: tokens_acquired = swap_amount_lamports / base_price
    let base_price_per_1m = 1000; // lamports per 1M tokens
    let tokens_acquired = swap_amount_lamports
        .checked_mul(1_000_000)
        .ok_or(FomoError::MathOverflow)?
        .checked_div(base_price_per_1m)
        .ok_or(FomoError::MathOverflow)?;

    require!(tokens_acquired >= min_tokens, FomoError::SlippageExceeded);

    // Burn tokens using the real SPL Token burn instruction
    // This reduces mint.supply on-chain
    let cpi_accounts = Burn {
        mint: ctx.accounts.mint.to_account_info(),
        from: ctx.accounts.tokens_to_burn.to_account_info(),
        authority: ctx.accounts.buyback_vault.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();

    let seeds = &[
        b"curve",
        ctx.accounts.mint.key().as_ref(),
        &[curve.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    token::burn(
        CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds),
        tokens_acquired,
    )?;

    // Update curve state
    curve.total_buyback_sol_spent = curve
        .total_buyback_sol_spent
        .checked_add(swap_amount_lamports)
        .ok_or(FomoError::MathOverflow)?;
    curve.total_tokens_burned = curve
        .total_tokens_burned
        .checked_add(tokens_acquired)
        .ok_or(FomoError::MathOverflow)?;
    curve.current_supply = curve
        .current_supply
        .checked_sub(tokens_acquired)
        .ok_or(FomoError::MathOverflow)?;
    curve.last_buyback_timestamp = Clock::get()?.unix_timestamp;

    // Create buyback event record for auditability
    let buyback_event = &mut ctx.accounts.buyback_event;
    buyback_event.curve = curve.key();
    buyback_event.timestamp = Clock::get()?.unix_timestamp;
    buyback_event.sol_spent = swap_amount_lamports;
    buyback_event.tokens_acquired = tokens_acquired;
    buyback_event.tokens_burned = tokens_acquired;
    buyback_event.new_total_burned = curve.total_tokens_burned;

    // Emit event
    emit!(BuybackExecuted {
        mint: ctx.accounts.mint.key(),
        sol_spent: swap_amount_lamports,
        tokens_acquired,
        tokens_burned: tokens_acquired,
        new_total_burned: curve.total_tokens_burned,
        timestamp: Clock::get()?.unix_timestamp,
    });

    // Also emit supply reduction event
    emit!(SupplyReduction {
        mint: ctx.accounts.mint.key(),
        amount_burned: tokens_acquired,
        total_burned: curve.total_tokens_burned,
        new_supply: curve.current_supply,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct BuybackAndBurn<'info> {
    #[account(mut)]
    pub buyback_bot: Signer<'info>,

    #[account(mut)]
    pub curve: Box<Account<'info, BondingCurve>>,

    #[account(mut)]
    pub mint: Box<Account<'info, anchor_spl::token::Mint>>,

    /// Buyback vault (program-owned PDA holding acquired tokens before burn)
    #[account(mut)]
    pub buyback_vault: Box<Account<'info, TokenAccount>>,

    /// Token account holding tokens to be burned
    #[account(mut)]
    pub tokens_to_burn: Box<Account<'info, TokenAccount>>,

    /// Buyback event record for auditability
    #[account(
        init,
        payer = buyback_bot,
        space = BuybackEvent::MAX_SIZE,
        seeds = [b"buyback", curve.key().as_ref(), &Clock::get()?.unix_timestamp.to_le_bytes()],
        bump,
    )]
    pub buyback_event: Box<Account<'info, BuybackEvent>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}
