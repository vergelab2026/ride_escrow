use anchor_lang::prelude::*;
use crate::{constants::*, error::ErrorCode, state::Ride};

#[derive(Accounts)]
pub struct CancelRide<'info>{
    #[account(mut)]
    pub rider:Signer<'info>,
    #[account(
        mut,
        seeds = [RIDE_SEED, ride.rider.as_ref(), &ride.ride_id.to_le_bytes()],
        bump = ride.bump,
        has_one = rider@ErrorCode::Unauthorized,
        close = rider
    )]
    pub ride: Account<'info, Ride>,
}

pub fn handle_cancel_ride(_ctx: Context<CancelRide>) -> Result<()>{
    // REQ-14 : 乗客は精算の前ならいつでも取り消せる。預かり額と家賃は close = rider で全部戻る（キャンセル料なし）
    // REQ-15 : has_one = rider で、乗客本人の署名でなければ断る（運行会社・他人は取り消せない）
    // 精算・返金・取り消しのどれかで ride は閉じるので、1回の乗車は1回しか終われない
    Ok(())

}
