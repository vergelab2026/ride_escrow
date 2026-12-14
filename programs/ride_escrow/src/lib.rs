pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("DgCuGpHmmm3N2w6JK93umC4vGxewTiEf5q6CksCUJadK");

#[program]
pub mod ride_escrow {
    use super::*;
    pub fn deposit_fare(
        ctx: Context<DepositFare>,
        ride_id: u64,
        amount: u64,
        operator: Pubkey,
    ) -> Result<()> {
        crate::instructions::deposit_fare::handle_deposit_fare(ctx, ride_id, amount, operator)
    }
pub fn settle_fare(ctx: Context<SettleFare>, final_fare: u64) -> Result<()> {
    crate::instructions::settle_fare::handle_settle_fare(ctx, final_fare)
}

pub fn claim_timeout_refund(ctx: Context<ClaimTimeoutRefund>) -> Result<()>{
    crate::instructions::claim_timeout_refund::handle_claim_timeout_refund(ctx)
}
pub fn cancel_ride(ctx: Context<CancelRide>) -> Result<()>{
    crate::instructions::cancel_ride::handle_cancel_ride(ctx)
}
}