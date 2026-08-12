use anchor_lang::prelude::*;

/// Metadata and tracking for created tokens
#[account]
pub struct TokenMetadata {
    /// The mint address
    pub mint: Pubkey,
    /// Creator/owner
    pub creator: Pubkey,
    /// Token name
    pub name: String,
    /// Token symbol
    pub symbol: String,
    /// Metadata URI (IPFS or HTTP)
    pub uri: String,
    /// Number of decimal places
    pub decimals: u8,
    /// Creation timestamp
    pub created_at: i64,
    /// Bump seed for PDA
    pub bump: u8,
}

impl TokenMetadata {
    pub const MAX_SIZE: usize = 8 + // discriminator
        32 + // mint
        32 + // creator
        50 + // name
        20 + // symbol
        200 + // uri
        1 + // decimals
        8 + // created_at
        1; // bump
}
