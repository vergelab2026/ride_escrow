use anchor_lang::prelude::*;

use crate::{constants::*, error::ErrorCode, state::Ride};

#[derive(Accounts)]
#[instruction(ride_id: u64)]
pub struct DepositFare<'info> {
    #[account(mut)]
    pub rider: Signer<'info>,
    #[account(
        init,
        payer = rider,
        space = 8 + Ride::INIT_SPACE,
        seeds = [RIDE_SEED, rider.key().as_ref(), &ride_id.to_le_bytes()],
        bump
    )]
    pub ride: Account<'info, Ride>,
    pub system_program: Program<'info, System>,
}

pub fn handle_deposit_fare(
    ctx: Context<DepositFare>,
    ride_id: u64,
    amount: u64,
    operator: Pubkey,
) -> Result<()> {
    // REQ-12：0 SOL は断る
    require!(amount > 0, ErrorCode::ZeroAmount);
    // REQ-02：1 SOL より多いと断る（ちょうど 1 SOL は通す）
    require!(amount <= MAX_DEPOSIT_LAMPORTS, ErrorCode::AmountTooLarge);

    // REQ-01：乗客 → ride に SOL を移す（System Program の transfer を CPI で呼ぶ）
    let cpi_accounts = anchor_lang::system_program::Transfer {
        from: ctx.accounts.rider.to_account_info(),
        to: ctx.accounts.ride.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(anchor_lang::system_program::ID, cpi_accounts);
    anchor_lang::system_program::transfer(cpi_ctx, amount)?;

    // 乗車の記録
    let ride = &mut ctx.accounts.ride;
    ride.rider = ctx.accounts.rider.key();
    ride.operator = operator; // REQ-13：乗客が指定した運行会社を記録
    ride.ride_id = ride_id;
    ride.deposit = amount;
    ride.deposited_at = Clock::get()?.unix_timestamp;
    ride.bump = ctx.bumps.ride;

    Ok(())
}