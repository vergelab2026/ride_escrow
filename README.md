# Driverless Taxi Escrow (ride_escrow)

A Solana program (Rust / Anchor) that holds a rider's fare in escrow for a driverless taxi ride.
The fare is either settled by the taxi operator, refunded to the rider if the ride is not settled within 2 hours, or cancelled by the rider before settlement.

> Turbin3 Q4 2026 Capstone. Devnet only, not audited. SOL used here is for demo purposes only.

## Devnet Program ID

[`DgCuGpHmmm3N2w6JK93umC4vGxewTiEf5q6CksCUJadK`](https://explorer.solana.com/address/DgCuGpHmmm3N2w6JK93umC4vGxewTiEf5q6CksCUJadK?cluster=devnet)

## Why

When a robotaxi has no driver, there is nobody in the car to take the fare or to give money back when something goes wrong.
This program holds the rider's deposit on-chain, so the money moves only by fixed rules:

- the operator is paid only the final fare, and the rest goes back to the rider
- if settlement is stuck (system or payment trouble), the rider can take the full deposit back after 2 hours
- the rider can cancel before the ride is settled and get everything back

The 2-hour window is a first guideline: it gives the operator time to fix trouble, while making sure the rider never loses the whole deposit.

## Architecture

```mermaid
flowchart LR
    R[Rider] -- "deposit_fare<br/>(up to 1 SOL)" --> P

    subgraph P["ride_escrow program"]
        A["Ride account (PDA)<br/>seeds: ride, rider, ride_id<br/>holds deposit + rent"]
    end

    O[Taxi operator] -- "settle_fare<br/>(final fare)" --> P
    R -- "claim_timeout_refund<br/>(after 2 hours)" --> P
    R -- "cancel_ride<br/>(before settlement)" --> P

    P -- "final fare" --> O2[Taxi operator]
    P -- "change + rent (settle)<br/>full deposit + rent (refund / cancel)" --> R2[Rider]
```

- **Ride account**: one PDA per ride, derived from the rider's key and a `ride_id`. It stores the rider, the operator, the deposit, the deposit time and the bump.
- **Checks before the code runs**: Anchor account constraints check the PDA seeds, the signer (`has_one = rider` / `has_one = operator`) and close the account, so each instruction body stays small.
- **Closing**: every way of ending a ride closes the ride account and returns the rent to the rider. A ride can end only once.

## Instructions

| ID | Instruction | Signer | What it does |
|---|---|---|---|
| IX-01 | `deposit_fare` | Rider | Deposits up to 1 SOL for a ride and records the taxi operator |
| IX-02 | `settle_fare` | Taxi operator | Pays the final fare to the operator, returns the change to the rider, and closes the ride |
| IX-03 | `claim_timeout_refund` | Rider | After 2 hours without settlement, refunds the full deposit to the rider and closes the ride |
| IX-04 | `cancel_ride` | Rider | Before settlement, returns the full deposit to the rider and closes the ride (no cancellation fee) |

A ride ends exactly once: by `settle_fare`, `claim_timeout_refund` or `cancel_ride`. All three close the ride account, so no further action is possible.

## Requirements and tests

Every requirement has at least one test. Tests run on [LiteSVM](https://github.com/LiteSVM/litesvm) and check balances to the lamport, including rent and transaction fees.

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
| REQ-14 | Behaviour | When the rider cancels a ride that is not settled yet, the program shall return the full deposit and the rent to the rider. | `test_cancel_ride::req14_rider_can_cancel_before_settle`, `test_cancel_ride::req14_cannot_cancel_after_settle` |
| REQ-15 | Access | The program shall only allow the rider of a ride to cancel that ride. | `test_cancel_ride::req15_only_rider_can_cancel` |

Refusals covered by tests (10): deposit over 1 SOL, deposit of 0 SOL, settlement by another operator, final fare over the deposit, settling twice, refund claimed by another rider, refund claimed before 2 hours, refund after settlement, cancel after settlement, cancel by anyone other than the rider.

## Build and test

```
anchor build --arch v0
cargo test
```

Result (2026-12-12): **16 passed** (`test_deposit_fare` 4, `test_settle_fare` 5, `test_claim_timeout_refund` 4, `test_cancel_ride` 3).

![16 tests passed](docs/tests_16_passed.png)

`--arch v0` is needed because LiteSVM 0.10 cannot load SBPF v3 programs.
Devnet only accepts new SBPF v3 programs, so the devnet binary is built separately with `anchor build` (v3, Solana CLI 4.3.0). Both binaries come from the same source; the v3 binary itself is not run through LiteSVM.

## Status

| Item | Status |
|---|---|
| Local tests | 16 / 16 passed |
| Devnet | Deployed 2026-12-07, upgraded with `cancel_ride` 2026-12-12 ([upgrade tx](https://explorer.solana.com/tx/4vKEqFFyL969AgngWDTQcpkyvQgxyT9juDxg3eupVmrJXNTp3cycUS4ta6wU8mMiL7KVPDQxRFcgPhWEWR2LUX28?cluster=devnet)) |

## Devnet run

Client: `programs/ride_escrow/examples/devnet_demo.rs` (`cargo run -p ride_escrow --example devnet_demo -- settle | deposit | refund <ride_id>`)

| Flow | Requirement | Result | Transaction |
|---|---|---|---|
| Deposit 0.5 SOL | REQ-01 | Success | [4a3Xvx…nbB8b](https://explorer.solana.com/tx/4a3Xvx5SPeSwwE45bqTJqkhEohPFfsrQJ9X1JEEZ66daG13uFwVg9YTcaQksTFeQFmYuF5bb1KagpGzaD7snbB8b?cluster=devnet) |
| Refund right after deposit | REQ-09 | Rejected with `TooEarly` (0x1774), as expected | (simulation only, not on chain) |
| Deposit 0.5 SOL, then settle at 0.3 SOL | REQ-04, REQ-05 | Operator received exactly 0.300000000 SOL; the rest and the rent went back to the rider | [deposit](https://explorer.solana.com/tx/5X37ZdXbwcaoh567vEUBvcxDd7gcox2C3FAD1QP4FqENT2fyeMyUYNFCf9DTvzkZK6C6mbxhaWXFDXJp5raQZAx5?cluster=devnet) / [settle](https://explorer.solana.com/tx/4g9sgiG57HM9A8yP8RY9UQuNUH2vzvo8G3PtC8t9bwi48k1988hMSyP56nKnNJ96axBTYmuZXFQjCkg31sFiztmi?cluster=devnet) |
| Refund 2 hours after deposit (2026-12-10) | REQ-08 | Rider got back 0.500574375 SOL = 0.5 deposit + 0.000579375 rent − 0.000005 fee; the ride account was closed | [refund](https://explorer.solana.com/tx/2UXiwcfCmWievV7u52v1NBBHgqki32wC3DPLpSdiYo7nj1VRsVyEn1W15KMGZndNU1Gb8SbxmYRKXqkCFsCr98ZW?cluster=devnet) |

## Out of scope (deferred on purpose)

- A cancellation fee (cancelling is free for now)
- Splitting the fare with the car owner
- Yen display and exchange rates; USDC or a yen stablecoin (deposits and refunds in anything other than SOL)
- A dispute process when the rider disagrees with the final fare
- Adding more deposit to the same ride
- A front-end app (planned next with React / Next.js; the demo uses tests and a CLI client for now)
