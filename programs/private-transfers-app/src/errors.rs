use anchor_lang::prelude::*;

#[error_code]
pub enum PrivateTransfersError {
    #[msg("Deposit amount too small")]
    DepositTooSmall,
}