# EduPay Kiosk

Kiosk-based tuition payment system using Stellar.

## Problem
Parents in Parañaque spend hours in line to pay tuition and risk late penalties.

## Solution
A kiosk processes payments instantly and records them on-chain using Stellar.

## Timeline
Week 1: Contract  
Week 2: UI  
Week 3: Integration  

## Stellar Features Used
- XLM/USDC transfers  
- Soroban smart contracts  
- Trustlines  

## Vision and Purpose
Eliminate long queues and digitize school payments.

## Prerequisites
- Rust  
- Soroban CLI  

## Build
soroban contract build  

## Test
cargo test  

## Deploy
soroban contract deploy --wasm target/wasm32-unknown-unknown/release/edu_pay_kiosk.wasm  

## Sample Call
soroban contract invoke \
--id <contract_id> \
--fn pay_tuition \
--arg student_id=STU1 \
--arg payer=<payer_address> \
--ar--arg amount=1000g school=<school_address> \
  
# EduPay Kiosk

Kiosk-based tuition payment system using Stellar.

## Problem
Parents in Parañaque spend hours in line to pay tuition and risk late penalties.

## Solution
A kiosk processes payments instantly and records them on-chain using Stellar.

## Timeline
Week 1: Contract  
Week 2: UI  
Week 3: Integration  

## Stellar Features Used
- XLM/USDC transfers  
- Soroban smart contracts  
- Trustlines  

## Vision and Purpose
Eliminate long queues and digitize school payments.

## Prerequisites
- Rust  
- Soroban CLI  

## Build
soroban contract build  

## Test
cargo test  

## Deploy
soroban contract deploy --wasm target/wasm32-unknown-unknown/release/edu_pay_kiosk.wasm  

## Sample Call
soroban contract invoke \
--id <contract_id> \
--fn pay_tuition \
--arg student_id=STU1 \
--arg payer=<payer_address> \
--ar--arg amount=1000g school=<school_address> \
  

## License
MIT

https://stellar.expert/explorer/testnet/tx/fd461dadeb402d3a6ca2ea103f5beab2929f3e0988190b121643351e3689687e
https://lab.stellar.org/smart-contracts/contract-explorer?$=network$id=testnet&label=Testnet&horizonUrl=https:////horizon-testnet.stellar.org&rpcUrl=https:////soroban-testnet.stellar.org&passphrase=Test%20SDF%20Network%20/;%20September%202015;&smartContracts$explorer$contractId=CBFSWQJWFXOTI4CAEXPB3FTD2QHD4JOBSVBZNAKATOURU65HIZXOZTVA;;