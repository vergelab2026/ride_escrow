use anchor_lang::prelude::*;

use crate::{constants::*, error::ErrorCode, state::Ride};

#[derive(Accounts)]
pub struct SettleFare<'info> {
     #[account(mut)]
     pub operator: Signer<'info>,
     #[account(mut)]
     pub rider: SystemAccount<'info>,
     #[account(
        mut,
        seeds = [RIDE_SEED, ride.rider.as_ref(), &ride.ride_id.to_le_bytes()],
        bump = ride.bump,
        has_one = operator @ ErrorCode::Unauthorized,
        has_one = rider @ ErrorCode::Unauthorized,
        close = rider
     )]
     pub ride: Account<'info, Ride>,
    }

    pub fn handle_settle_fare(ctx: Context<SettleFare>, final_fare: u64) -> Result<()> {
        // REQ-06 : 確定運賃が預かり額より多いと断る（ちょうどは通す）
        require!(
            final_fare <= ctx.accounts.ride.deposit,
            ErrorCode::FareExceedsDeposit
        );

        // REQ-04 : 確定運賃を ride から運行会社へ移す
        ctx.accounts.ride.sub_lamports(final_fare)?;
        ctx.accounts.operator.add_lamports(final_fare)?;

        // REQ-05 : 残り（預かり額 - 確定運賃）と家賃は、close = rider で乗客に戻る
        // REQ-11 : close で ride が消えるので、同じ乗車はもう精算できない
        Ok(())
    }     