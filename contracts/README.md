# ApexCalculus Smart Contracts

Soroban-based smart contracts for the ApexCalculus Deep Liquidity Tranching & Fixed-Income DeFi Optimizer.

## Features

- **CAP-0082 Compliance**: Checked 256-bit integer arithmetic for overflow protection
- **Multi-tier Tranche System**: Senior, Mezzanine, and Junior tranches with different risk/reward profiles
- **Dynamic Interest Calculation**: Second-by-second compound interest with safe overflow handling
- **Automatic Rebalancing**: Capital rotation between tranches based on pool health
- **Emergency Fallback**: Void return safety catches for overflow scenarios

## Contract Structure

### ApexCalculusVault
Main vault contract handling:
- Collateral deposits and withdrawals
- Borrowing against collateral
- Yield calculation with compound interest
- Tranche rebalancing
- Emergency fallback mechanisms

## Tranche Tiers

1. **Senior**: Lowest risk, 150% collateral ratio, 1.0x reward multiplier
2. **Mezzanine**: Medium risk, 125% collateral ratio, 1.5x reward multiplier  
3. **Junior**: Highest risk, 110% collateral ratio, 2.0x reward multiplier

## Build

```bash
cd contracts
cargo build --release
```

## Test

```bash
cargo test
```

## Deploy

```bash
soroban contract deploy --wasm target/wasm32-unknown-unknown/release/apex_calculus_contracts.wasm
```
