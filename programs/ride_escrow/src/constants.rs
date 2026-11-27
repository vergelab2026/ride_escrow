use anchor_lang::prelude::*;

#[constant]
pub const COUNTER_SEED: &[u8] = b"counter";

#[constant]
pub const HELLO_WORLD_LAMPORTS: u64 = 1;

#[constant]
pub const MAX_COUNT: u64 = 10;

#[constant]
pub const RIDE_SEED: &[u8] = b"ride";

// 1回の乗車で預けられる上限：1 SOL（REQ-02）
#[constant]
pub const MAX_DEPOSIT_LAMPORTS: u64 = 1_000_000_000;

// 時間切れ返金までの時間：2時間（REQ-08・09、段階3で使う）
#[constant]
pub const REFUND_TIMEOUT_SECONDS: i64 = 2 * 60 * 60;