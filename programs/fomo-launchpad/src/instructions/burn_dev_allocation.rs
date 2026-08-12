use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Token, TokenAccount};
use crate::state::*;
use crate::errors::FomoError;
use crate::events::*;

pub fn burn_dev_allocation(ctx: Context<BurnDevAllocation>) -> Result<()> {
    let curve = &ctx.accounts.curve;
    
    // Get the burn amount (entire initial supply since no dev allocation escrow exists)
    // In practice, this burns the full initial supply that was minted during initialization
    let burn_amount = ctx.accounts.dev_token_account.amount;
    
    require!(burn_amount > 0, FomoError::DevAllocationAlreadyBurned);

    // Invoke SPL Token burn instruction to reduce token supply
    // This uses the REAL burn instruction which decreases mint.supply on-chain
    let cpi_accounts = Burn {
        mint: ctx.accounts.mint.to_account_info(),
        from: ctx.accounts.dev_token_account.to_account_info(),
        authority: ctx.accounts.curve.to_account_info(),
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
        burn_amount,
    )?;

    // Update curve state to reflect the burn
    let curve_mut = &mut ctx.accounts.curve;
    curve_mut.current_supply = curve_mut
        .current_supply
        .checked_sub(burn_amount)
        .ok_or(FomoError::MathOverflow)?;
    curve_mut.total_tokens_burned = curve_mut
        .total_tokens_burned
        .checked_add(burn_amount)
        .ok_or(FomoError::MathOverflow)?;

    // Emit event
    emit!(DevAllocationBurned {
        mint: ctx.accounts.mint.key(),
        burn_amount,
        timestamp: Clock::get()?.unix_timestamp,
    });

    // Also emit supply reduction event
    emit!(SupplyReduction {
        mint: ctx.accounts.mint.key(),
        amount_burned: burn_amount,
        total_burned: curve_mut.total_tokens_burned,
        new_supply: curve_mut.current_supply,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct BurnDevAllocation<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(mut)]
    pub curve: Box<Account<'info, BondingCurve>>,

    #[account(mut)]
    pub mint: Box<Account<'info, anchor_spl::token::Mint>>,

    /// Token account holding the dev allocation to be burned
    #[account(mut)]
    pub dev_token_account: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, anchor_spl::token::Token>,
}
