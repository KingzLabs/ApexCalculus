# ApexCalculus

**Deep Liquidity Tranching & Fixed-Income DeFi Optimizer**

A yield-rebalancing clearing house for tokenized Real-World Assets (RWAs) and institutional money market vaults, splitting pooled capital into distinct risk-and-reward profiles.

## 🚀 Overview

ApexCalculus is a DeFi protocol built on Stellar's Soroban smart contract platform. It implements multi-tier tranche vaults with risk-adjusted yields, real token transfers via Stellar Asset Contracts (SAC), and automatic capital rebalancing.

## 🏗️ Architecture

### Smart Contracts (Rust/Soroban)
- **Multi-tier Tranche System**: Senior, Mezzanine, and Junior tranches with different risk/reward profiles
- **Checked Arithmetic**: All financial calculations use Rust's `checked_*` methods with `overflow-checks = true` in the release profile, preventing silent overflow
- **Real Token Integration**: Deposits, borrows, repayments, and withdrawals transfer actual tokens via the Stellar Asset Contract (SAC) interface
- **Persistent Storage**: User positions use `persistent()` storage with TTL extension on every interaction, preventing ledger eviction
- **Dynamic Interest Calculation**: O(1) compound interest via Taylor-series approximation of e^(rt)
- **Automatic Rebalancing**: Capital rotation between tranches based on pool utilization

### Frontend (Next.js 15 + Shadcn UI)
- **Freighter Wallet Integration**: Connect via the Freighter browser extension
- **Live Data**: Pool metrics fetched from the backend API every 5 seconds
- **Interactive Dashboard**: Yield charts, health factor gauge, tranche vaults, collateral metrics

### Backend (Python/FastAPI)
- **Off-chain Tracking Engine**: Monitors pool state via Stellar Horizon and Soroban RPC
- **Automatic Rebalancing**: Monitors utilization and triggers rebalancing when thresholds are exceeded
- **Real-time WebSocket**: Live updates for frontend clients
- **Historical Analysis**: SQLite-backed metrics tracking

## 📦 Installation

### Prerequisites
- Node.js 18+
- Python 3.9+
- Rust 1.70+
- Stellar CLI (`cargo install --locked stellar-cli --features opt`)

### Smart Contracts

```bash
cd contracts
cargo build --release --target wasm32-unknown-unknown
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/apex_calculus_contracts.wasm \
  --network testnet \
  --source <YOUR_SECRET_KEY>
```

### Frontend

```bash
cd frontend
npm install
npm run dev
```

### Backend

```bash
cd backend
pip install -r requirements.txt
python main.py
```

## 🔧 Configuration

### Environment Variables

**Frontend (.env.local)**
```
NEXT_PUBLIC_API_URL=http://localhost:8000
NEXT_PUBLIC_CONTRACT_ADDRESS=<deployed_contract_address>
NEXT_PUBLIC_TOKEN_ADDRESS=<xlm_sac_address>
```

**Backend (.env)**
```
DATABASE_URL=sqlite:///./apex_calculus.db
STELLAR_RPC_URL=https://soroban-testnet.stellar.org
HORIZON_URL=https://horizon-testnet.stellar.org
CONTRACT_ADDRESS=<deployed_contract_address>
NETWORK_PASSPHRASE=Test SDF Network ; September 2015
```

## 🎯 Features

### Tranche Tiers

| Tier | Collateral Ratio | Reward Multiplier | Target APY |
|---|---|---|---|
| Senior | 150% | 1.0x | ~4–5% |
| Mezzanine | 125% | 1.5x | ~7–8% |
| Junior | 110% | 2.0x | ~11–12% |

### Contract Functions

- `initialize(admin, token)` — Deploy and configure the vault
- `deposit(user, tranche, amount)` — Transfer tokens in, record collateral
- `withdraw(user, tranche, amount)` — Return tokens, reduce collateral
- `borrow(user, tranche, amount)` — Transfer tokens out against collateral
- `repay(user, tranche, amount)` — Transfer tokens in, reduce debt
- `calculate_yield(tranche, principal, seconds)` — O(1) compound yield
- `rebalance_tranches()` — Admin: rotate capital when utilization > 80%
- `emergency_fallback(user, tranche)` — Admin: move position to emergency vault
- `set_interest_rate(rate)` — Admin: update global base rate

### Risk Management

- **Health Factor Monitoring**: Real-time collateralization tracking
- **Withdrawal Protection**: Cannot withdraw below required collateral ratio
- **Overflow-Safe Calculations**: All arithmetic uses checked operations
- **TTL Management**: Persistent storage entries are bumped on every interaction

## 🔐 Security

- **Overflow Protection**: `overflow-checks = true` in release profile; all arithmetic uses `checked_*` methods
- **Authorization**: Every user-facing function calls `user.require_auth()`; admin functions call `admin.require_auth()`
- **Storage Safety**: User positions in `persistent()` storage with 30-day TTL bumps; config in `instance()` storage
- **No Reentrancy Risk**: Soroban's execution model prevents reentrancy by design

## 📊 API Documentation

- `GET /api/health` — Health check
- `GET /api/pools/metrics` — Current pool metrics
- `GET /api/tranches/{tranche_id}` — Specific tranche data
- `GET /api/rebalancing/events` — Recent rebalancing events
- `POST /api/rebalancing/trigger` — Manual rebalancing trigger
- `GET /api/collateral/distribution` — Asset distribution
- `WS /ws` — Real-time WebSocket updates

## 🧪 Testing

```bash
cd contracts
cargo test
```

18 tests covering: initialize, deposit, withdraw, borrow, repay, full cycle, yield calculation, pool metrics, interest rate management, emergency fallback, rebalancing, and overflow protection.

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Ensure `cargo test` passes with zero warnings
5. Submit a pull request

## 📄 License

MIT License — see LICENSE file for details

## 🙏 Acknowledgments

- Stellar Development Foundation for the Soroban smart contract platform
- Radix UI for component primitives
- Recharts for data visualization
- FastAPI for the backend API

---

**Built with ❤️ by KingzLabs**
