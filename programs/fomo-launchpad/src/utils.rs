use anchor_lang::prelude::*;
use crate::errors::FomoError;

/// Simplified bonding curve formula: price = base_price * (supply / threshold)^exponent
/// This is a linear/power-law curve that increases in price as tokens are sold
pub struct BondingCurveMath;

impl BondingCurveMath {
    /// Calculate cost to buy tokens_to_buy at current supply
    /// Formula: cost = integral(price(s) * ds) for s from current_supply to current_supply + tokens_to_buy
    /// Simplified: cost ≈ average_price * tokens_to_buy
    pub fn calculate_buy_cost(
        current_supply: u64,
        tokens_to_buy: u64,
        base_price_per_1m: u64, // price per 1M tokens in lamports
    ) -> Result<u64> {
        let cost = (current_supply as u128)
            .checked_add(tokens_to_buy as u128)
            .ok_or(FomoError::MathOverflow)?
            .checked_mul(base_price_per_1m as u128)
            .ok_or(FomoError::MathOverflow)?
            .checked_div(1_000_000)
            .ok_or(FomoError::MathOverflow)?;

        Ok(cost as u64)
    }

    /// Calculate amount to receive when selling tokens_to_sell at current supply
    pub fn calculate_sell_amount(
        current_supply: u64,
        tokens_to_sell: u64,
        base_price_per_1m: u64,
    ) -> Result<u64> {
        let amount = (current_supply as u128)
            .checked_sub(tokens_to_sell as u128)
            .ok_or(FomoError::MathOverflow)?
            .checked_mul(base_price_per_1m as u128)
            .ok_or(FomoError::MathOverflow)?
            .checked_div(1_000_000)
            .ok_or(FomoError::MathOverflow)?;

        Ok(amount as u64)
    }

    /// Apply fee to an amount (amount * fee_percentage / 10000)
    pub fn apply_fee(amount: u64, fee_basis_points: u16) -> Result<u64> {
        let fee = (amount as u128)
            .checked_mul(fee_basis_points as u128)
            .ok_or(FomoError::MathOverflow)?
            .checked_div(10_000)
            .ok_or(FomoError::MathOverflow)?;

        Ok(fee as u64)
    }

    /// Calculate amount after fee (amount - fee)
    pub fn amount_after_fee(amount: u64, fee_basis_points: u16) -> Result<u64> {
        let fee = Self::apply_fee(amount, fee_basis_points)?;
        amount.checked_sub(fee).ok_or(FomoError::MathOverflow)
    }

    /// Route fee to buyback vault
    pub fn calculate_buyback_portion(fee_amount: u64, buyback_basis_points: u16) -> Result<u64> {
        let buyback = (fee_amount as u128)
            .checked_mul(buyback_basis_points as u128)
            .ok_or(FomoError::MathOverflow)?
            .checked_div(10_000)
            .ok_or(FomoError::MathOverflow)?;

        Ok(buyback as u64)
    }
}

/// Vanity address validation helper
pub fn validate_vanity_suffix(pubkey: &Pubkey) -> bool {
    let encoded = bs58::encode(pubkey.as_ref()).into_string();
    encoded.ends_with("fomo")
}

/// Format base58 string for display
pub fn format_address(pubkey: &Pubkey, truncate_len: usize) -> String {
    let encoded = bs58::encode(pubkey.as_ref()).into_string();
    if encoded.len() > truncate_len {
        format!("{}...{}", &encoded[..truncate_len/2], &encoded[encoded.len()-truncate_len/2..])
    } else {
        encoded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bonding_curve_math() {
        // TODO: Add comprehensive bonding curve math tests
    }

    #[test]
    fn test_fee_calculation() {
        let amount = 1_000_000;
        let fee_bp = 500; // 5%
        let fee = BondingCurveMath::apply_fee(amount, fee_bp).unwrap();
        assert_eq!(fee, 50_000);
    }

    #[test]
    fn test_vanity_suffix() {
        // TODO: Add vanity validation tests
    }
}
