# MelinPay

A Stellar-powered water delivery payment system for Melinroe Water Station in Colgante, Pampanga that enables instant, transparent, and dispute-free payments for daily water deliveries using USDC on the Stellar network via Soroban smart contracts.

---

## Problem

Melinroe Water Station currently relies on manual cash payments and handwritten logs, which often leads to:

- Delayed payments  
- Missing transaction records  
- Payment disputes between customers and delivery staff  

---

## Solution

MelinPay replaces manual processes with a blockchain-based payment system using Stellar USDC and Soroban smart contracts.

Each delivery payment is:
- Recorded on-chain  
- Verifiable and tamper-proof  
- Automatically stored for transparency and auditing  

---

## Features

- USDC-based payment system on Stellar  
- Soroban smart contract for delivery tracking  
- On-chain payment history  
- Transparent and dispute-free records  
- CLI-based testing and interaction  

---

## Stellar Tools Used

- Soroban Smart Contracts  
- Stellar Testnet Network  
- USDC on Stellar  
- Stellar CLI  

---

## Smart Contract Address (Testnet)

CBXRP45JAD33EFMWASMRXRPKUVNDUVLZXZWUD5XFMSOBEAA6I6B5XR5V

Explorer:
https://lab.stellar.org/r/testnet/contract/CBXRP45JAD33EFMWASMRXRPKUVNDUVLZXZWUD5XFMSOBEAA6I6B5XR5V

---

## Deployment Transaction

https://stellar.expert/explorer/testnet/tx/68401803d66315f3cfdc548387c6a4ddccb6dcccd32280a9445bb19d9baf72a5

---

## Project Timeline

Day 1: Project setup and contract initialization  
Day 2: Implement `pay_delivery` function  
Day 3: Store payment records on-chain  
Day 4: CLI testing on testnet  
Day 5: Final deployment on Stellar testnet  

---

## Prerequisites

- Rust (stable)
- Soroban CLI
- Stellar Testnet account

Check versions:

```bash
rustc --version
soroban --version

<img width="1908" height="1021" alt="Screenshot 2026-05-26 121105" src="https://github.com/user-attachments/assets/c528e965-d73e-4227-a05a-a3fcc7aad148" />




