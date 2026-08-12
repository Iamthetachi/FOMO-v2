use anchor_lang::prelude::*;

#[error_code]
pub enum FomoError {
    #[msg("Invalid fee percentage (must be 0-10000)")]
    InvalidFeePercentage,

    #[msg("Invalid buyback percentage (must be 0-10000)")]
    InvalidBuybackPercentage,

    #[msg("Insufficient output amount")]
    InsufficientOutput,

    #[msg("Insufficient input amount")]
    InsufficientInput,

    #[msg("Math overflow")]
    MathOverflow,

    #[msg("Curve already graduated to AMM")]
    AlreadyGraduated,

    #[msg("Curve has not reached graduation threshold")]
    ThresholdNotReached,

    #[msg("Token name too long")]
    TokenNameTooLong,

    #[msg("Token symbol too long")]
    TokenSymbolTooLong,

    #[msg("Invalid mint authority")]
    InvalidMintAuthority,

    #[msg("Invalid token account")]
    InvalidTokenAccount,

    #[msg("Curve is paused")]
    CurvePaused,

    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("Dev allocation already burned")]
    DevAllocationAlreadyBurned,

    #[msg("Buyback vault vault error")]
    BuybackVaultError,

    #[msg("Slippage tolerance exceeded")]
    SlippageExceeded,
}
