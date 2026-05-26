# SaveShield

SaveShield is a Stellar Soroban-powered smart savings wallet that helps users avoid impulse spending by showing real-time spending warnings before purchases.

---

## Problem

Students and young workers in the Philippines often fail to reach savings goals because impulsive purchases from food delivery apps, online shopping, and gaming transactions slowly reduce their savings without proper awareness.

---

## Solution

SaveShield connects a user wallet to a Soroban smart contract that checks savings progress whenever a purchase is attempted.

Before the purchase is completed, the app shows a warning notification like:

> “This purchase may delay your savings goal.”

The user can:
- Continue Purchase
- Cancel and Save

The decision and updated savings balance are recorded on-chain using Stellar.

---

## Timeline

### Week 1
- Smart contract setup
- Goal creation logic
- Savings storage

### Week 2
- Purchase warning system
- Wallet authentication
- Contract testing

### Week 3
- Mobile UI integration
- Notifications
- Dashboard

### Week 4
- Testnet deployment
- Final demo
- Bug fixes

---

## Stellar Features Used

- Soroban Smart Contracts
- Stellar Wallet Authentication
- On-chain Storage
- USDC-compatible transactions
- Trustlines

---

## Vision and Purpose

SaveShield helps students and freelancers develop better financial habits using behavioral finance and blockchain transparency.

Instead of only tracking expenses, the app actively intervenes before unnecessary spending happens.

---

## MVP Demo Flow

1. User creates a savings goal
2. User deposits savings
3. User attempts a purchase
4. Smart contract checks goal impact
5. Warning notification appears
6. User confirms or cancels purchase
7. Savings update is stored on-chain

Demo time:
Under 2 minutes

---

## Prerequisites

Install:

- Rust
- Cargo
- Soroban CLI
- Stellar Testnet Account

---

## Build Contract

```bash
soroban contract build

#DeployedContract
CA6PA3ILFREV2WOEXWPCD6OVQIXMTV6A2XJSIYK3FYYBFR6KDIURSK46

#Proof
![alt text](Screenshot.png)