use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub count: u64,
    pub authority: Pubkey,
}

#[account]
#[derive(InitSpace)]
pub struct Ride {
    pub rider: Pubkey,
    pub operator: Pubkey,
    pub ride_id: u64,
    pub deposit: u64,
    pub deposited_at: i64,
    pub bump: u8,
}