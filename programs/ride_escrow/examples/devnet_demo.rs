// devnetでride_escrowを通じて動かす（預ける→精算/預ける→時間切れ返金）
// cargo run --example devnet_demo --settle   預ける→すぐ精算
// cargo run --example devnet_demo --deposit  返金用に預ける（すぐ返金を請求して、断られるのを見る）
// cargo run --example devnet_demo --refund <ride_id>2時間たってから返金を請求する

use std::time::{SystemTime, UNIX_EPOCH};
use anchor_lang::{
    prelude::Pubkey,
    solana_program::{instruction::Instruction, system_program},
    InstructionData, ToAccountMetas,
};
use solana_keypair::Keypair;
use solana_message::{Message, VersionedMessage};
use solana_rpc_client::rpc_client::RpcClient;
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;

const RPC_URL: &str = "https://api.devnet.solana.com";
const SOL: u64 = 1_000_000_000;

//　----ブロック2：鍵ファイルを読む・アドレスを求める ----

// solana-keygenが作ったJSON（64個の数字）から鍵を読む
fn load_keypair(path: &str) -> Keypair{
    let text = std::fs::read_to_string(path).expect("鍵ファイルが読めない");
    let bytes: Vec<u8> = text
    .trim()
    .trim_start_matches('[')
    .trim_end_matches(']')
    .split(',')
    .map(|s| s.trim().parse::<u8>().expect("鍵ファイルの形が違う"))
    .collect();
let mut secret = [0u8; 32];
secret.copy_from_slice(&bytes[..32]);
Keypair::new_from_array(secret)
}

// その乗車のRideアカウントのアドレス（tests/common/mod.rsと同じ）
fn ride_pda(rider: &Pubkey, ride_id: u64) -> Pubkey{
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

// ----ブロック3:送る・残高を表示する----

// 命令を一つ送る。手数料はpayerが払う。成功ならExplorerのリンク、失敗ならエラーを表示
fn send(client: &RpcClient, ix: Instruction, payer: &Keypair, signers: &[&Keypair], label: &str) -> bool {
    let blockhash = client.get_latest_blockhash().expect("blockhashが取れない");
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()),
&blockhash);
let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg),
signers).unwrap();
    match client.send_and_confirm_transaction(&tx){
        Ok(sig) =>{
            println!("[{label}]成功 https://explorer.solana.com/tx/{sig}?cluster=devnet");
            true
        }
        Err(e) =>{
            println!("[{label}]断られた{e}");
            false
        }
    }
}

// 残高をSOLで表示する
fn show(client: &RpcClient, who: &Pubkey, label: &str){
    let lamports = client.get_balance(who).unwrap_or(0);
    println!(" {label}: {:.9} SOL", lamports as f64 / SOL as f64);
}

// ---- ブロック4：3つの命令を送る

// deposit_fare（乗客が署名して払う）
fn deposit(client: &RpcClient,  rider: &Keypair, ride_id: u64, amount: u64, operator: Pubkey)
-> bool{
    let ix = Instruction::new_with_bytes(
        ride_escrow::id(),
        &ride_escrow::instruction::DepositFare{ ride_id, amount, operator }.data(),
        ride_escrow::accounts::DepositFare{
            rider: rider.pubkey(),
            ride: ride_pda(&rider.pubkey(), ride_id),
            system_program: system_program::ID,
        }
        .to_account_metas(None),
    );
    send(client, ix, rider, &[rider], "deposit_fare")
}

// settle_fate（運行会社が署名。手数料は乗客が払うので、運行会社はSOL 0から始められる）
fn settle(client: &RpcClient, rider: &Keypair, operator: &Keypair, ride_id: u64, final_fare:u64)
 -> bool{
    let ix = Instruction::new_with_bytes(
        ride_escrow::id(),
        &ride_escrow::instruction::SettleFare{ final_fare }.data(),
        ride_escrow::accounts::SettleFare{
            operator: operator.pubkey(),
            rider: rider.pubkey(),
            ride: ride_pda(&rider.pubkey(), ride_id),
        }
        .to_account_metas(None),
    );
    send(client, ix, rider, &[rider, operator], "settle_fare")
 }

 // claim_timeout_refund（乗客が署名して払う）
 fn claim(client: &RpcClient, rider: &Keypair, ride_id: u64) -> bool{
    let ix = Instruction::new_with_bytes(
        ride_escrow::id(),
    &ride_escrow::instruction::ClaimTimeoutRefund{}.data(),
ride_escrow::accounts::ClaimTimeoutRefund{
    rider: rider.pubkey(),
    ride: ride_pda(&rider.pubkey(), ride_id),
}
.to_account_metas(None),
);
send(client, ix, rider, &[rider], "claim_timeout_refund")
 }

// ---- ブロック5：main（どの流れを動かすか） ----
fn now_secs() -> u64{
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
}

fn main(){
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let client = RpcClient::new(RPC_URL.to_string());
    let home = std::env::var("HOME").unwrap();
    let rider = load_keypair(&format!("{home}/.config/solana/id.json"));
    let operator = load_keypair(&format!("{home}/.config/solana/operator.json"));
    println!("乗客     {}", rider.pubkey());
    println!("運行会社 {}", operator.pubkey());

    match mode {
        // 預ける 0.5 SOL → 確定運賃 0.3 SOL で精算（REQ-01・04・05）
        "settle" => {
            let ride_id = now_secs();
            println!("ride_id  {ride_id}");
            println!("前");
            show(&client, &rider.pubkey(), "乗客");
            show(&client, &operator.pubkey(), "運行会社");
            if deposit(&client, &rider, ride_id, SOL / 2, operator.pubkey()) {
                show(&client, &ride_pda(&rider.pubkey(), ride_id), "預かり（ride）");
                settle(&client, &rider, &operator, ride_id, SOL * 3 / 10);
            }
            println!("後");
            show(&client, &rider.pubkey(), "乗客");
            show(&client, &operator.pubkey(), "運行会社");
        }
        // 預ける 0.5 SOL → すぐ返金を請求して断られる（REQ-09）
        "deposit" => {
            let ride_id = now_secs();
            println!("ride_id  {ride_id}");
            if deposit(&client, &rider, ride_id, SOL / 2, operator.pubkey()) {
                show(&client, &ride_pda(&rider.pubkey(), ride_id), "預かり（ride）");
                claim(&client, &rider, ride_id);
                println!("2時間たったら: cargo run --example devnet_demo -- refund {ride_id}");
            }
        }
        // 2時間たってから返金を請求する（REQ-08）
        "refund" => {
            let ride_id: u64 = args.get(2).expect("ride_id を付けて").parse().expect("ride_id は数字");
            println!("ride_id  {ride_id}");
            show(&client, &rider.pubkey(), "乗客（前）");
            claim(&client, &rider, ride_id);
            show(&client, &rider.pubkey(), "乗客（後）");
        }
        _ => println!("使い方: cargo run --example devnet_demo -- settle | deposit | refund <ride_id>"),
    }
}
