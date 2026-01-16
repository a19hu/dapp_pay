use anchor_lang::prelude::*;


#[error_code]
pub enum ErrorCode {
 
    #[msg("Unauthorized access")]
    Unauthorized,

    #[msg("Invalid Organization name length")]
    InvalidOrgNameLength,

    #[msg("Invalid salary amount")]
    InvalidSalaryAmount,

    #[msg("Invalid amount")]
    InvalidAmount,

    #[msg("Insufficient funds in treasury")]
    InsufficientFunds,

    #[msg("Missing worker account in remaining accounts")]
    MissingWorkerAccount,

    #[msg("Invalid worker PDA ")]
    InvalidWorkerPDA,

    #[msg("Invalid worker wallet pubkey")]
    InvalidWorkerWallet,

    #[msg("Math overflow")]
    MathOverflow,

    #[msg("Invalid number of accounts")]
    InvalidNumberOfAccounts,

    #[msg("Invalid PDA")]
    InvalidPDA,
}