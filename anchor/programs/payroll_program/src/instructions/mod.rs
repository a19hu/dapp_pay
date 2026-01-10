use anchor_lang::prelude::*;


#[error_code]
pub enum ErrorCode {
 
    #[msg("Unauthorized access")]
    Unauthorized,

    #[msg("Invalid Organization name length")]
    InvalidOrgNameLength,

}