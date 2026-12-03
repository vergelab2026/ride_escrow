mod common;
use common::*;

// ２時間（秒）
const TWO_HOURS: i64 = 2 * 60 *60;

// ---- REQ-07 ----
// Given乗客Aが0.5 SOLを預けて２時間たっている
// When 乗客Bが返金を請求する
// Then 失敗し、預かり額は0.5 SOLのまま
#[test]
fn req07_only_rider_can_claim(){
    let (mut svm, rider_a) = setup();
    let operator = new_operator(&mut svm);
    let rider_b = Keypair::new();
    svm.airdrop(&rider_b.pubkey(), SOL).unwrap();
    let ride_id = 1;
    let ride = ride_pda(&rider_a.pubkey(), ride_id);

    // Given:乗客Aが 0.5 SOLを預けて２時間たっている
    assert!(deposit_fare(&mut svm, &rider_a, ride_id, SOL /2, operator.pubkey()));
    advance_clock(&mut svm, TWO_HOURS);

    // When:乗客Bが、乗客Aの乗車の返金を請求する
    let ok = claim_timeout_refund(&mut svm, &rider_b, rider_a.pubkey(), ride_id);

    // Then:失敗し、預かり額は 0.5 SOL のまま
    assert!(!ok);
    assert_eq!(read_ride(&svm, &ride).deposit, SOL / 2);
}

// ---- REQ-08 ----
// Given 乗客が 0.5 SOL を預けて２時間たち、精算されていない
// When 乗客が返金を請求する
// Then 乗客の残高が 0.5 SOL 増え、乗車が閉じている
#[test]
fn req08_full_refund_after_two_hours(){
    let (mut svm, rider) = setup();
    let operator = new_operator(&mut svm);
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

    // Given:0.5 SOLを預けて、ちょうど２時間たつ
    assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator.pubkey()));
    let ride_account = svm.get_account(&ride).unwrap();
    let rent = svm.minimum_balance_for_rent_exemption(ride_account.data.len());
    let rider_before = balance(&svm, &rider.pubkey());
    advance_clock(&mut svm, TWO_HOURS);

    // When
    assert!(claim_timeout_refund(&mut svm, &rider, rider.pubkey(), ride_id));

    // Then:乗客は0.5 SOL増える（家賃も戻る。署名した乗客が手数料を払う）
    let rider_after = balance(&svm, &rider.pubkey());
    assert_eq!(rider_after - rider_before, SOL / 2 + rent - TX_FEE);
    // Then:乗車が閉じている
    assert!(svm.get_account(&ride).is_none());
}

// ---- REQ-09 ----
// Given 乗客が 0.5 SOL を預けて1時間たっている
// When  乗客が返金を請求する
// Then  失敗し、預かり額は 0.5 SOL のまま
#[test]
fn req09_reject_before_two_hours() {
    let (mut svm, rider) = setup();
    let operator = new_operator(&mut svm);
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

    // Given：0.5 SOL を預けて1時間たつ
    assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator.pubkey()));
    advance_clock(&mut svm, TWO_HOURS / 2);

    // When
    let ok = claim_timeout_refund(&mut svm, &rider, rider.pubkey(), ride_id);

    // Then：失敗し、預かり額は 0.5 SOL のまま
    assert!(!ok);
    assert_eq!(read_ride(&svm, &ride).deposit, SOL / 2);
}

// ---- REQ-10 ----
// Given 乗客が 0.5 SOL を預け、運行会社が確定運賃 0.3 SOL で精算し終えている（運行会社へ 0.3、乗客へ 0.2）
// When  2時間たってから乗客が時間切れの返金を請求する
// Then  失敗し、運行会社と乗客への支払いの合計は 0.5 SOL のまま
#[test]
fn req10_never_pay_more_than_deposit() {
    let (mut svm, rider) = setup();
    let operator = new_operator(&mut svm);
    let ride_id = 1;
    let ride = ride_pda(&rider.pubkey(), ride_id);

    // Given：0.5 SOL を預ける
    assert!(deposit_fare(&mut svm, &rider, ride_id, SOL / 2, operator.pubkey()));
    let ride_account = svm.get_account(&ride).unwrap();
    let rent = svm.minimum_balance_for_rent_exemption(ride_account.data.len());
    let operator_start = balance(&svm, &operator.pubkey());
    let rider_start = balance(&svm, &rider.pubkey());

    // Given：0.3 SOL で精算し終えている
    assert!(settle_fare(&mut svm, &operator, rider.pubkey(), ride_id, SOL * 3 / 10));
    let operator_settled = balance(&svm, &operator.pubkey());
    let rider_settled = balance(&svm, &rider.pubkey());
    // 支払い：運行会社へ 0.3（手数料は運行会社が払った）、乗客へ 0.2（家賃は別に戻った）
    let paid_to_operator = operator_settled + TX_FEE - operator_start;
    let paid_to_rider = rider_settled - rent - rider_start;
    assert_eq!(paid_to_operator + paid_to_rider, SOL / 2);

    // When：2時間たってから、乗客が返金を請求する
    advance_clock(&mut svm, TWO_HOURS);
    let ok = claim_timeout_refund(&mut svm, &rider, rider.pubkey(), ride_id);

    // Then：失敗する
    assert!(!ok);
    // Then：運行会社には何も増えていない
    assert_eq!(balance(&svm, &operator.pubkey()), operator_settled);
    // Then：乗客にも何も増えていない（失敗した取引の手数料だけ減る）
    assert_eq!(balance(&svm, &rider.pubkey()), rider_settled - TX_FEE);
    // → 支払いの合計は 0.5 SOL のまま
}
