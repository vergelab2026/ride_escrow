mod common;
use common::*;

// ---- REQ-14 ----
//  Given乗客が0.5 SOL を預け、まだ精算されていない
// When乗客が取り出す
// Then乗客に0.5SPL と家賃が全部戻り、乗客が閉じている

#[test]
fn req14_rider_can_cancel_before_settle(){
    let (mut svm, rider) = setup();
    let operator = new_operator(&mut svm);
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

    // Given:0.5 SOLを預ける（時計は進めない＝2時間待たなくてもよい）
    assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator.pubkey()));
    let ride_account = svm.get_account(&ride).unwrap();
    let rent = svm.minimum_balance_for_rent_exemption(ride_account.data.len());
    let rider_before = balance(&svm, &rider.pubkey());

    // When
    assert!(cancel_ride(&mut svm, &rider, rider.pubkey(), ride_id));

    // Then:0.5 SOLと家賃が戻る（署名した乗客が手数料を払う）。キャンセル料は無い
    let rider_after = balance(&svm, &rider.pubkey());
    assert_eq!(rider_after - rider_before, SOL / 2 + rent - TX_FEE);
    // Then:乗客が閉じている
    assert!(svm.get_account(&ride).is_none());
}

// ----REQ-14（精算のあと） ----
// Given乗客が0.5 SOLを預け、運行会社が0.3 SOLで精算し終えている
// When乗客が取り消す
// Then失敗し、運行会社にも乗客にも何も増えない
#[test]
fn req14_cannot_cancel_after_settle(){
    let (mut svm, rider) = setup();
    let operator = new_operator(&mut svm);
    let ride_id = 1;

    // Given：預けて、精算し終えている
    assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator.pubkey()));
    assert!(settle_fare(&mut svm, &operator, rider.pubkey(), ride_id, SOL * 3 / 10));
    let operator_settled = balance(&svm, &operator.pubkey());
    let rider_settled = balance(&svm, &rider.pubkey());

    // When
    let ok = cancel_ride(&mut svm, &rider, rider.pubkey(), ride_id);

    // Then：失敗する
    assert!(!ok);
    assert_eq!(balance(&svm, &operator.pubkey()), operator_settled);
    // 失敗した取引でも手数料は引かれる
    assert_eq!(balance(&svm, &rider.pubkey()), rider_settled - TX_FEE);
}

// ---- REQ-15 ----
// Given 乗客が 0.5 SOL を預け、まだ精算されていない
// When  運行会社が、その乗車を取り消そうとする
// Then  失敗し、預かり額は 0.5 SOL のまま
#[test]
fn req15_only_rider_can_cancel() {
    let (mut svm, rider) = setup();
    let operator = new_operator(&mut svm);
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

    // Given
    assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator.pubkey()));

    // When：運行会社が、乗客の乗車を取り消そうとする
    let ok = cancel_ride(&mut svm, &operator, rider.pubkey(), ride_id);

    // Then：失敗し、預かり額は 0.5 SOL のまま
    assert!(!ok);
    assert_eq!(read_ride(&svm, &ride).deposit, SOL / 2);

}