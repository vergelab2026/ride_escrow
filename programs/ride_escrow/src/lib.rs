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

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        crate::instructions::initialize::handle_initialize(ctx)
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        crate::instructions::increment::handle_increment(ctx)
    }

    pub fn deposit_fare(
        ctx: Context<DepositFare>,
        ride_id: u64,
        amount: u64,
        operator: Pubkey,
    ) -> Result<()> {
        crate::instructions::deposit_fare::handle_deposit_fare(ctx, ride_id, amount, operator)
    }
}