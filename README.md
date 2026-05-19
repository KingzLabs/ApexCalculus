# ApexCalculus

**Deep Liquidity Tranching & Fixed-Income DeFi Optimizer**

A yield-rebalancing clearing house for tokenized Real-World Assets (RWAs) and institutional money market vaults, splitting pooled capital into distinct risk-and-reward profiles.

## 🚀 Overview

ApexCalculus is a sophisticated DeFi protocol that implements multi-tier tranche vaults with advanced risk management and yield optimization strategies. The protocol leverages CAP-0082 (Checked 256-bit integer arithmetic) for safe overflow protection in high-precision financial calculations.

## 🏗️ Architecture

### Smart Contracts (Rust/Soroban)
- **Multi-tier Tranche System**: Senior, Mezzanine, and Junior tranches with different risk/reward profiles
- **CAP-0082 Compliance**: Checked 256-bit integer arithmetic for overflow protection
- **Dynamic Interest Calculation**: Second-by-second compound interest with safe overflow handling
- **Automatic Rebalancing**: Capital rotation between tranches based on pool health
- **Emergency Fallback**: Void return safety catches for overflow scenarios

### Frontend (Next.js 15 + Shadcn UI)
- **Institutional Investor Interface**: Professional dashboard for managing positions
- **Real-time Metrics**: Live yield decay charts, health factors, and collateralization metrics
- **Interactive Visualizations**: Recharts-based analytics for pool performance
- **Responsive Design**: Modern UI built with Tailwind CSS and Shadcn components

### Backend (Python/FastAPI)
- **Off-chain Tracking Engine**: Monitors global pools across the network
- **Automatic Rebalancing**: AI-driven prompts for rebalancing actions
- **Real-time WebSocket**: Live updates for frontend clients
- **Historical Analysis**: Database-backed metrics tracking

## 📦 Installation

### Prerequisites
- Node.js 18+
- Python 3.9+
- Rust 1.70+
- Soroban CLI

### Smart Contracts

```bash
cd contracts
cargo build --release
soroban contract deploy --wasm target/wasm32-unknown-unknown/release/apex_calculus_contracts.wasm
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

Create `.env` files in each directory:

**Frontend (.env.local)**
```
NEXT_PUBLIC_API_URL=http://localhost:8000
NEXT_PUBLIC_CONTRACT_ADDRESS=your_contract_address
```

**Backend (.env)**
```
DATABASE_URL=sqlite:///./apex_calculus.db
SOROBAN_NETWORK=public
CONTRACT_ADDRESS=your_contract_address
```

## 🎯 Features

### Tranche Tiers

1. **Senior Tranche**
   - Lowest risk profile
   - 150% collateral ratio
   - 1.0x reward multiplier
   - ~4-5% APY

2. **Mezzanine Tranche**
   - Medium risk profile
   - 125% collateral ratio
   - 1.5x reward multiplier
   - ~7-8% APY

3. **Junior Tranche**
   - Highest risk profile
   - 110% collateral ratio
   - 2.0x reward multiplier
   - ~11-12% APY

### Risk Management

- **Health Factor Monitoring**: Real-time collateralization tracking
- **Automatic Liquidation Protection**: Safety mechanisms for undercollateralized positions
- **Capital Rotation**: Dynamic rebalancing based on market conditions
- **Emergency Fallback**: Overflow-safe calculations prevent protocol freezing

### Yield Optimization

- **Compound Interest**: Second-by-second precision calculations
- **Tranche-specific Rates**: Risk-adjusted APY for each tier
- **Dynamic Rebalancing**: Automatic capital allocation optimization
- **Historical Analytics**: Performance tracking and forecasting

## 🔐 Security

- **CAP-0082 Compliance**: Checked arithmetic prevents overflow attacks
- **Audit-Ready**: Comprehensive test coverage
- **Emergency Controls**: Admin functions for crisis management
- **Rate Limiting**: API protection against abuse

## 📊 API Documentation

### Backend API

- `GET /api/health` - Health check
- `GET /api/pools/metrics` - Current pool metrics
- `GET /api/tranches/{tranche_id}` - Specific tranche data
- `GET /api/rebalancing/events` - Recent rebalancing events
- `POST /api/rebalancing/trigger` - Manual rebalancing trigger
- `GET /api/collateral/distribution` - Asset distribution
- `WS /ws` - Real-time WebSocket updates

## 🧪 Testing

### Smart Contracts

```bash
cd contracts
cargo test
```

### Backend

```bash
cd backend
pytest
```

### Frontend

```bash
cd frontend
npm test
```

## 📈 Performance

- **Transaction Speed**: < 2s for standard operations
- **API Response**: < 100ms for most endpoints
- **WebSocket Latency**: < 50ms real-time updates
- **Scalability**: Designed for high-throughput institutional use

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## 📄 License

MIT License - see LICENSE file for details

## 🙏 Acknowledgments

- Soroban SDK for smart contract infrastructure
- Radix UI for beautiful component primitives
- Recharts for data visualization
- FastAPI for high-performance backend

## 📞 Support

- GitHub Issues: https://github.com/KingzLabs/ApexCalculus/issues
- Documentation: https://docs.apexcalculus.io (coming soon)

---

**Built with ❤️ by KingzLabs**
