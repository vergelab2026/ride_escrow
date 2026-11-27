use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Only the counter authority can update this counter")]
    Unauthorized,
    #[msg("Counter has reached the maximum value")]
    CounterOverflow,
    #[msg("Deposit amount must be greater than zero")]
    ZeroAmount,
    #[msg("Deposit amount exceeds the 1 SOL limit")]
    AmountTooLarge,
    #[msg("Final fare exceeds the deposited amount")]
    FareExceedsDeposit,
    #[msg("Timeout refund is not available yet")]
    TooEarly,
}