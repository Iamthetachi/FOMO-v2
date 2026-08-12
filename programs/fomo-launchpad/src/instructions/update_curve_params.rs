use anchor_lang::prelude::*;
use crate::state::*;
use crate::errors::FomoError;
use crate::events::*;

pub fn update_curve_params(
    ctx: Context<UpdateCurveParams>,
    fee_percentage: Option<u16>,
    buyback_percentage: Option<u16>,
) -> Result<()> {
    let curve = &mut ctx.accounts.curve;

    // Only creator can update parameters
    require!(
        ctx.accounts.creator.key() == curve.creator,
        FomoError::Unauthorized
    );

    if let Some(new_fee) = fee_percentage {
        require!(new_fee <= 10_000, FomoError::InvalidFeePercentage);
        curve.fee_percentage = new_fee;
    }

    if let Some(new_buyback) = buyback_percentage {
        require!(new_buyback <= 10_000, FomoError::InvalidBuybackPercentage);
        curve.buyback_percentage = new_buyback;
    }

    // Emit event
    emit!(CurveParametersUpdated {
        mint: curve.mint,
        fee_percentage,
        buyback_percentage,
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct UpdateCurveParams<'info> {
    pub creator: Signer<'info>,

    #[account(
        mut,
        constraint = curve.creator == creator.key(),
    )]
    pub curve: Box<Account<'info, BondingCurve>>,
}
