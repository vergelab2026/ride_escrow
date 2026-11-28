use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Only the rider or operator of this ride can do this")]
    Unauthorized,
    #[msg("Deposit amount must be greater than zero")]
    ZeroAmount,
    #[msg("Deposit amount exceeds the 1 SOL limit")]
    AmountTooLarge,
    #[msg("Final fare exceeds the deposited amount")]
    FareExceedsDeposit,
    #[msg("Timeout refund is not available yet")]
    TooEarly,
}