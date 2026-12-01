mod common;
use common::*;

// ---- REQ-03 ----
// Given 乗客が運行会社Aの乗車に 0.5 SOLを預けている
// When 運行会社Bが精算しようとする
// Then 失敗し、預かり額は 0.5 SOL のまま
#[test]
fn req03_only_operator_can_settle() {
    let (mut svm, rider) = setup();
    let operator_a = new_operator(&mut svm);
    let operator_b = new_operator(&mut svm);
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

// Given
assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator_a.pubkey()));

// When : 運行会社Bが 0.3 SOL で精算しようとする
let ok = settle_fare(&mut svm, &operator_b, rider.pubkey(), ride_id, SOL * 3 / 10);

// Then : 失敗し、預かり額は 0.5 SOL のまま
assert!(!ok);
assert_eq!(read_ride(&svm, &ride).deposit, SOL / 2);

}

// ---- REQ-04 ----
// Given 乗客が 0.5 SOL を預かている
// When 運行会社が確定運賃 0.3 SOL で精算する
// Then 運行会社の残高が 0.3 SOL増えている
#[test]
fn req04_operator_receives_final_fare() {
    let (mut svm, rider) = setup();
    let operator = new_operator(&mut svm);
    let ride_id = 1;

    // Given
    assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator.pubkey()));
    let operator_before = balance(&svm, &operator.pubkey());

    // When
    assert!(settle_fare(&mut svm, &operator, rider.pubkey(), ride_id, SOL * 3 / 10));

    // Then : 運行会社は 0.3 SOL 増える（署名した運行会社が手数料を払うので、そのぶんを引く）
    let operator_after = balance(&svm, &operator.pubkey());
    assert_eq!(operator_after - operator_before, SOL * 3 / 10 - TX_FEE);
}

// ---- REQ-05 ----
// Given 乗客が 0.5 SOL を預けている
// When 運行会社が確定運賃 0.3 SOL で精算する
// Then 乗客の残高が 0.2 SOL 増えている
#[test]
fn req05_rider_receives_change() {
    let (mut svm, rider) = setup();
    let operator = new_operator(&mut svm);
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id); 

// Given
assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator.pubkey()));
let rider_before = balance(&svm, &rider.pubkey());
let ride_account = svm.get_account(&ride).unwrap();
let rent = svm.minimum_balance_for_rent_exemption(ride_account.data.len());

// When
assert!(settle_fare(&mut svm, &operator, rider.pubkey(), ride_id, SOL * 3 / 10));

// Then : 乗客は 0.2 SOL 増える（ride を閉じるので、預けたときの家賃も一緒に戻る）
let rider_after = balance(&svm, &rider.pubkey());
assert_eq!(rider_after - rider_before, SOL * 2 / 10 + rent);
}

// ---- REQ-06 ----
// Given 乗客が 0.5 SOL を預けている
// When 運行会社が確定運賃 0.6 SOL で精算しようとする
// Then 失敗し、預かり額は 0.5 SOLのまま
#[test]
fn req06_reject_fare_over_deposit() {
    let (mut svm, rider) = setup();
    let operator = new_operator(&mut svm);
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

// Given
assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator.pubkey()));

// When : 0.6 SOL で精算しようとする
let ok = settle_fare(&mut svm, &operator, rider.pubkey(), ride_id, SOL * 6 / 10);

// Then : 失敗し、預かり額は 0.5 SOL のまま
assert!(!ok);
assert_eq!(read_ride(&svm, &ride).deposit, SOL / 2);
}

// ---- REQ-11 ----
// Given 運行会社が乗車を精算し終えている
// When 運行会社がもう一度精算する
// Then 失敗し、運行会社と乗客の残高は変わらない
#[test]
fn req11_cannot_settle_twice() {
    let (mut svm, rider) = setup();
    let operator = new_operator(&mut svm);
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

// Given : 0.5 SOL を預け、 0.3 SOL で精算し終えている
assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator.pubkey()));
assert!(settle_fare(&mut svm, &operator, rider.pubkey(), ride_id, SOL * 3 / 10));
assert!(svm.get_account(&ride).is_none()); // ride は閉じている
let operator_before = balance(&svm, &operator.pubkey());
let rider_before = balance(&svm, &rider.pubkey());

// When : もう一度精算する
// 同じ中身の取引は「もう処理済み」で弾かれてしまうので、ブロックハッシュを変えてから送る
svm.expire_blockhash();
let ok = settle_fare(&mut svm, &operator, rider.pubkey(), ride_id, SOL * 3 / 10);

// Then : 失敗し、残高は変わらない（運行会社は失敗した取引の手数料だけ引かれる）
assert!(!ok);
assert_eq!(balance(&svm, &operator.pubkey()), operator_before - TX_FEE);
assert_eq!(balance(&svm, &rider.pubkey()), rider_before);

}