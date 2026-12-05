# Driverless Taxi Escrow (ride_escrow)

A Solana program (Rust / Anchor) that holds a rider's fare in escrow for a driverless taxi ride.
The fare is either settled by the taxi operator, or refunded to the rider if the ride is not settled within 2 hours.

> Turbin3 Q4 2026 Capstone. Devnet only, not audited. SOL used here is for demo purposes only.

## Instructions

| ID | Instruction | Signer | What it does |
|---|---|---|---|
| IX-01 | `deposit_fare` | Rider | Deposits up to 1 SOL for a ride and records the taxi operator |
| IX-02 | `settle_fare` | Taxi operator | Pays the final fare to the operator, returns the change to the rider, and closes the ride |
| IX-03 | `claim_timeout_refund` | Rider | After 2 hours without settlement, refunds the full deposit to the rider and closes the ride |

A ride ends exactly once: by `settle_fare` or by `claim_timeout_refund`. Both close the ride account, so no further action is possible.

## Requirements and tests

Every requirement has exactly one test. Tests run on [LiteSVM](https://github.com/LiteSVM/litesvm) and check balances to the lamport, including rent and transaction fees.

| REQ | Type | Requirement | Test |
|---|---|---|---|
| REQ-01 | Behaviour | When a rider deposits a fare for a ride, the program shall hold that amount for that ride. | `test_deposit_fare::req01_deposit_exactly_1_sol` |
| REQ-02 | Refusal | If the deposit is more than 1 SOL, the program shall refuse the deposit. | `test_deposit_fare::req02_reject_over_1_sol` |
| REQ-03 | Access | The program shall only allow the taxi operator of a ride to settle that ride. | `test_settle_fare::req03_only_operator_can_settle` |
| REQ-04 | Behaviour | When the taxi operator settles a ride with a final fare, the program shall pay the final fare to the taxi operator. | `test_settle_fare::req04_operator_receives_final_fare` |
| REQ-05 | Behaviour | When the taxi operator settles a ride with a final fare, the program shall refund the deposit minus the final fare to the rider. | `test_settle_fare::req05_rider_receives_change` |
| REQ-06 | Refusal | If the final fare is more than the deposit, the program shall refuse the settlement. | `test_settle_fare::req06_reject_fare_over_deposit` |
| REQ-07 | Access | The program shall only allow the rider of a ride to claim its timeout refund. | `test_claim_timeout_refund::req07_only_rider_can_claim` |
| REQ-08 | Behaviour | When the rider claims a refund for a ride that is still not settled 2 hours after the deposit, the program shall refund the full deposit to the rider. | `test_claim_timeout_refund::req08_full_refund_after_two_hours` |
| REQ-09 | Refusal | If less than 2 hours have passed since the deposit, the program shall refuse the timeout refund. | `test_claim_timeout_refund::req09_reject_before_two_hours` |
| REQ-10 | Rule | The program shall never pay out more than the deposit of a ride, whatever actions are taken. | `test_claim_timeout_refund::req10_never_pay_more_than_deposit` |
| REQ-11 | Rule | The program shall never let a ride end more than once, whatever actions are taken. | `test_settle_fare::req11_cannot_settle_twice` |
| REQ-12 | Refusal | If the deposit is 0 SOL, the program shall refuse the deposit. | `test_deposit_fare::req12_reject_zero_sol` |
| REQ-13 | Behaviour | When a rider deposits a fare, the program shall record the taxi operator the rider names as the operator of that ride. | `test_deposit_fare::req13_operator_is_recorded` |

Refusals covered by tests (8): deposit over 1 SOL, deposit of 0 SOL, settlement by another operator, final fare over the deposit, settling twice, refund claimed by another rider, refund claimed before 2 hours, refund after settlement.

## Build and test

```
anchor build --arch v0
cargo test
```

Result (2026-12-03): **13 passed** (`test_deposit_fare` 4, `test_settle_fare` 5, `test_claim_timeout_refund` 4).

`--arch v0` is needed because LiteSVM 0.10 cannot load SBPF v3 programs.

## Status

| Item | Status |
|---|---|
| Local tests | 13 / 13 passed |
| Devnet | not yet |

## Out of scope (deferred on purpose)

- Cancelling a ride (the cancellation fee rule is not decided yet)
- Splitting the fare with the car owner
- Yen display and exchange rates; USDC or a yen stablecoin (deposits and refunds in anything other than SOL)
- A dispute process when the rider disagrees with the final fare
- Adding more deposit to the same ride
- A front-end app (the demo uses tests only)