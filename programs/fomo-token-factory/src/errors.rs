use anchor_lang::prelude::*;

#[error_code]
pub enum TokenFactoryError {
    #[msg("Token name too long")]
    NameTooLong,

    #[msg("Token symbol too long")]
    SymbolTooLong,

    #[msg("URI too long")]
    UriTooLong,

    #[msg("Invalid decimals")]
    InvalidDecimals,

    #[msg("Metadata creation failed")]
    MetadataCreationFailed,

    #[msg("Mint creation failed")]
    MintCreationFailed,

    #[msg("Unauthorized")]
    Unauthorized,
}
