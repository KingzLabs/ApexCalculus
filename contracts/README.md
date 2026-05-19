# ApexCalculus Smart Contracts

Soroban-based smart contracts for the ApexCalculus Deep Liquidity Tranching & Fixed-Income DeFi Optimizer.

## Features

- **Overflow-Safe Arithmetic**: All financial calculations use Rust's `checked_*` methods with `overflow-checks = true` in the release profile
- **Multi-tier Tranche System**: Senior, Mezzanine, and Junior tranches with different risk/reward profiles
- **Real Token Integration**: Deposits, borrows, repayments, and withdrawals transfer actual tokens via the Stellar Asset Contract (SAC) interface
- **Persistent Storage**: User positions use `persistent()` storage with TTL extension on every interaction, preventing ledger eviction
- **Dynamic Interest Calculation**: O(1) compound interest via Taylor-series approximation of e^(rt)
- **Automatic Rebalancing**: Capital rotation between tranches based on pool health
- **Emergency Fallback**: Admin-controlled position migration to emergency vault

## Contract Structure

### ApexCalculusVault
Main vault contract handling:
- Collateral deposits and withdrawals (with real token transfers)
- Borrowing against collateral (with real token transfers)
- Debt repayment (with real token transfers)
- Yield calculation with compound interest
- Tranche rebalancing
- Emergency fallback mechanisms

## Tranche Tiers

1. **Senior**: Lowest risk, 150% collateral ratio, 1.0x reward multiplier
2. **Mezzanine**: Medium risk, 125% collateral ratio, 1.5x reward multiplier
3. **Junior**: Highest risk, 110% collateral ratio, 2.0x reward multiplier

## Storage Design

| Data | Storage Type | TTL |
|---|---|---|
| Admin, token address, interest rate | `instance()` | ~2 days, bumped on every call |
| User positions, pool totals | `persistent()` | ~30 days, bumped on every interaction |

## Build

```bash
cd contracts
cargo build --release --target wasm32-unknown-unknown
```

## Test

```bash
cargo test
```

18 tests covering all contract functions with zero warnings.

## Deploy

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/apex_calculus_contracts.wasm \
  --network testnet \
  --source <YOUR_SECRET_KEY>
```
