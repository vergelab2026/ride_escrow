use anchor_lang::prelude::*;
use crate::{constants::*, error::ErrorCode, state::Ride};

#[derive(Accounts)]
pub struct ClaimTimeoutRefund<'info>{
    #[account(mut)]
    pub rider: Signer<'info>,
    #[account(
        mut,
        seeds = [RIDE_SEED, ride.rider.as_ref(), &ride.ride_id.to_le_bytes()],
        bump = ride.bump,
        has_one = rider @ ErrorCode::Unauthorized,
        close = rider
    )]
    pub ride: Account<'info, Ride>,
}

pub fn handle_claim_timeout_refund(ctx: Context<ClaimTimeoutRefund>) -> Result<()>{
    // REQ-09 : 預けてから2時間たつ前は断わる（ちょうど２時間は通す）
    let now = Clock::get()?.unix_timestamp;
    require!(
        now >= ctx.accounts.ride.deposited_at + REFUND_TIMEOUT_SECONDS,
        ErrorCode::TooEarly
    );

    // REQ-08 : 預かり額の金額と家賃は、 Close = rider で乗客に戻る
    // REQ-10・11 : 精算済なら ride はもう閉じているので、ここまで来られない
    Ok(())
}
