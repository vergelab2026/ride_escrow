use {
    anchor_lang::{
        prelude::Pubkey,
        solana_program::{instruction::Instruction, system_program},
        AccountDeserialize, InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

const SOL: u64 = 1_000_000_000;
// 署名１つあたりの手数料（LiteSVMの標準）
const TX_FEE: u64 = 5_000;

// ---- 共通の準備（REQ-02 以降のテストでも使う） ----

// プログラムを読み込み、2 SOL を持った乗客を作る
fn setup() -> (LiteSVM, Keypair) {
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

// その乗車のRide アカウントのアドレス（seeds は仕様書どおり）
fn ride_pda(rider: &Pubkey, ride_id: u64) -> Pubkey {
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

// deposit_fare を1回送る。成功したら true
fn deposit_fare(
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
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[instruction], Some(&rider.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[rider]).unwrap();
    svm.send_transaction(tx).is_ok()
}

// Ride アカウントの中身を読み
fn read_ride(svm: &LiteSVM, ride: &Pubkey) -> ride_escrow::state::Ride{
    let account = svm.get_account(ride).unwrap();
    let mut data: &[u8] = &account.data;
    ride_escrow::state::Ride::try_deserialize(&mut data).unwrap()
}

// ---- REQ-01 ----
// Given 乗客が 2 SOL を持ち、この乗車にはまだ何も預けていない
// When 乗客が上限ちょうどの 1 SOL を預ける
// Then この乗客の預かり額が　1 SOL になり、乗客の残高が 1 SOL 減っている

#[test]
fn req01_deposit_exactly_1_sol(){
    let (mut svm, rider) = setup();
    let operator = Pubkey::new_unique();
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

// Given
assert!(svm.get_account(&ride).is_none());
let rider_before = svm.get_balance(&rider.pubkey()).unwrap();
assert_eq!(rider_before, 2*SOL);

// When
assert!(deposit_fare(&mut svm, &rider, ride_id, SOL, operator));

// Then : 預かり額が 1 SOL
let state = read_ride(&svm, &ride);
assert_eq!(state.deposit, SOL);

// Then : Ride アカウントの残高 = 家賃 + 1 SOL
let ride_account = svm.get_account(&ride).unwrap();
let rent = svm.minimum_balance_for_rent_exemption(ride_account.data.len());
assert_eq!(ride_account.lamports, rent + SOL);

// Then : 乗客の残高は「1 SOL + 家賃 + 手数料」だけ減っている
let rider_after = svm.get_balance(&rider.pubkey()).unwrap();
assert_eq!(rider_before - rider_after, SOL + rent + TX_FEE); 

}

// ---- REQ-02 ----
// Given 乗客が 2 SOL を持っている
// When 乗客が 1.5 SOL を預けようとする
// Then 失敗し、乗客の残高は 2 SOL のまま、預かりは作られない
#[test]
fn req02_reject_over_1_sol() {
    let (mut svm, rider) = setup();
    let operator = Pubkey::new_unique();
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

// Given
assert_eq!(svm.get_balance(&rider.pubkey()).unwrap(), 2 * SOL);

// When : 1.5 SOL を預けようとする
let ok = deposit_fare(&mut svm, &rider, ride_id, SOL + SOL / 2, operator);

// Then : 失敗する
assert!(!ok);
// Then : 乗客の残高は 2 SOL のまま
assert_eq!(svm.get_balance(&rider.pubkey()).unwrap(), 2* SOL - TX_FEE);
// Then : 預かり（Ride アカウント）は作られない
assert!(svm.get_account(&ride).is_none());
}

// ---- REQ-12 ----
// Gine 乗客が 2 SOL を持っている
// When 乗客が 0 SOL を預けようとする
// Then 失敗し、預かりは作られない
#[test]
fn req12_reject_zero_sol() {
    let (mut svm, rider) = setup();
    let operator = Pubkey::new_unique();
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

// Given
assert_eq!(svm.get_balance(&rider.pubkey()).unwrap(), 2 * SOL);

// When : 0 SOL を預けようとする
let ok = deposit_fare(&mut svm, &rider, ride_id, 0, operator);

// Then : 失敗し、預かりは作らない
assert!(!ok);
assert!(svm.get_account(&ride).is_none());
}

// ---- REQ-13 ----
// Given 乗客が 2 SOL を持っている
// When 乗客が運行会社Aを指定して O.5 SOL を預ける
// Then この乗車の運行会社は A になっている
#[test]
fn req13_operator_is_recorded() {
    let(mut svm, rider) = setup();
    let operator_a = Pubkey::new_unique();
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

// Given
assert_eq!(svm.get_balance(&rider.pubkey()).unwrap(), 2 * SOL);

// When : 運行会社Aを指定して 0.5 SOL を預ける
assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator_a));

// Then : この乗車の運行会社はA
let state = read_ride(&svm, &ride);
assert_eq!(state.operator, operator_a);

}