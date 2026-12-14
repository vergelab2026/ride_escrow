// テストで共通に使う準備と関数
// test_deposit_fare.rs と test_settle_fare.rs の両方から 'mod common;'で読み込む
#![allow(dead_code)]

pub use {
    anchor_lang::{
        prelude::{Clock, Pubkey},
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

pub const SOL: u64 = 1_000_000_000;
// 署名１つあたりの手数料（LiteSVMの標準）
pub const TX_FEE: u64 = 5_000;

// プログラムを読み込み、2 SOL を持った乗客を作る
pub fn setup() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();
    let bytes = include_bytes!(concat!(
        env!("CARGO_TARGET_TMPDIR"),
        "/../deploy/ride_escrow.so"
    ));
    svm.add_program(ride_escrow::id(), bytes).unwrap();
    let rider = Keypair::new();
    svm.airdrop(&rider.pubkey(), 2 * SOL).unwrap();
    (svm, rider)
}

// 1 SOL を持った運行会社を作る（手数料を払うため）
pub fn new_operator(svm: &mut LiteSVM) -> Keypair {
    let operator = Keypair::new();
    svm.airdrop(&operator.pubkey(), SOL).unwrap();
    operator
}

// その乗車の Ride アカウントのアドレス（seeds は仕様書どおり）
pub fn ride_pda(rider: &Pubkey, ride_id: u64) -> Pubkey {
    Pubkey::find_program_address(
        &[
            ride_escrow::constants::RIDE_SEED,
            rider.as_ref(),
            &ride_id.to_le_bytes(),
        ],
        &ride_escrow::id(),
    )
    .0
}

// 命令を１つ送る。成功したら true
fn send(svm: &mut LiteSVM, instruction: Instruction, signer: &Keypair) -> bool {
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&signer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[signer]).unwrap();
    svm.send_transaction(tx).is_ok()
}

// deposit_fare を1回送る（乗客が署名）
pub fn deposit_fare(
    svm: &mut LiteSVM,
    rider: &Keypair,
    ride_id: u64,
    amount: u64,
    operator: Pubkey,
) -> bool {
    let instruction = Instruction::new_with_bytes(
        ride_escrow::id(),
        &ride_escrow::instruction::DepositFare{
            ride_id,
            amount,
            operator,
        }
        .data(),
    ride_escrow::accounts::DepositFare {
        rider: rider.pubkey(),
        ride: ride_pda(&rider.pubkey(), ride_id),
        system_program: system_program::ID,
        }    
        .to_account_metas(None),
    );
    send(svm, instruction, rider)
}

// settle_fare を1回送る（運行会社が署名）
pub fn settle_fare(
    svm: &mut LiteSVM,
    operator: &Keypair,
    rider: Pubkey,
    ride_id: u64,
    final_fare: u64,
) -> bool {
    let instruction = Instruction::new_with_bytes(
        ride_escrow::id(),
        &ride_escrow::instruction::SettleFare { final_fare }.data(),
        ride_escrow::accounts::SettleFare {
            operator: operator.pubkey(),
            rider,
            ride: ride_pda(&rider, ride_id),
        }
        . to_account_metas(None),
    );
    send(svm, instruction, operator)
}

// claim_timeout_refund を１回送る（Signerが署名。rideはride_ownerの乗車）
pub fn claim_timeout_refund(
    svm: &mut LiteSVM,
    signer: &Keypair,
    ride_owner: Pubkey,
    ride_id: u64,
) ->bool {
    let instruction = Instruction::new_with_bytes(
        ride_escrow::id(),
        &ride_escrow::instruction::ClaimTimeoutRefund{}.data(),
        ride_escrow::accounts::ClaimTimeoutRefund{
            rider: signer.pubkey(),
            ride: ride_pda(&ride_owner, ride_id),
        }
        .to_account_metas(None),
    );
    send(svm, instruction, signer)
}

// テストの中の時計をseconds秒進める
pub fn advance_clock(svm: &mut LiteSVM, seconds: i64){
    let mut clock: Clock = svm.get_sysvar();
    clock.unix_timestamp += seconds;
    svm.set_sysvar(&clock);
}

// Ride アカウントの中身を読む
pub fn read_ride(svm: &LiteSVM, ride: &Pubkey) -> ride_escrow::state::Ride {
    let account = svm.get_account(ride).unwrap();
    let mut data: &[u8] = &account.data;
    ride_escrow::state::Ride::try_deserialize(&mut data).unwrap()
}

// 残高を読む
pub fn balance(svm: &LiteSVM, who: &Pubkey) -> u64 {
    svm.get_balance(who).unwrap()
}

// cancel_rideを1回送る（signerが署名。rideはride_ownerの乗車）
pub fn cancel_ride(svm: &mut LiteSVM, signer: &Keypair, ride_owner: Pubkey, ride_id: u64) -> bool{
    let instruction = Instruction::new_with_bytes(
        ride_escrow::id(),
        &ride_escrow::instruction::CancelRide{}.data(),
        ride_escrow::accounts::CancelRide{
            rider: signer.pubkey(),
            ride: ride_pda(&ride_owner, ride_id),
        }
        .to_account_metas(None),
    );
    send(svm, instruction, signer)
}
