#!/usr/bin/env bash
# deploy.sh — Build and deploy ApexCalculus to Stellar testnet
# Usage: ./deploy.sh [--mainnet]
set -euo pipefail

NETWORK="${1:-testnet}"
WASM="contracts/target/wasm32v1-none/release/apex_calculus_contracts.wasm"
ENV_FILE="backend/.env"

echo "==> Building WASM for $NETWORK..."
cd contracts
cargo build --release --target wasm32v1-none
cd ..

echo "==> Checking deployer identity..."
if ! stellar keys address deployer &>/dev/null; then
  echo "No 'deployer' key found. Generating..."
  stellar keys generate deployer --network "$NETWORK"
  ADDR=$(stellar keys address deployer)
  echo "Funding $ADDR via friendbot..."
  curl -s "https://friendbot.stellar.org?addr=$ADDR" | python3 -c \
    "import sys,json; r=json.load(sys.stdin); print('Funded:', r.get('hash','error')[:20] if 'hash' in r else r)"
fi

echo "==> Deploying contract to $NETWORK..."
CONTRACT_ID=$(stellar contract deploy \
  --wasm "$WASM" \
  --source deployer \
  --network "$NETWORK" \
  2>&1 | grep -E '^[A-Z0-9]{56}$' | tail -1)

if [ -z "$CONTRACT_ID" ]; then
  echo "ERROR: Could not parse contract ID from deploy output."
  exit 1
fi
echo "Contract deployed: $CONTRACT_ID"

echo "==> Getting XLM SAC address..."
TOKEN_ID=$(stellar contract id asset --asset native --network "$NETWORK")
echo "XLM SAC: $TOKEN_ID"

echo "==> Initializing contract..."
ADMIN=$(stellar keys address deployer)
stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source deployer \
  --network "$NETWORK" \
  -- initialize \
  --admin "$ADMIN" \
  --token "$TOKEN_ID"

echo "==> Writing $ENV_FILE..."
if [ "$NETWORK" = "mainnet" ]; then
  RPC_URL="https://soroban.stellar.org"
  HORIZON_URL="https://horizon.stellar.org"
  PASSPHRASE="Public Global Stellar Network ; September 2015"
else
  RPC_URL="https://soroban-testnet.stellar.org"
  HORIZON_URL="https://horizon-testnet.stellar.org"
  PASSPHRASE="Test SDF Network ; September 2015"
fi

cat > "$ENV_FILE" <<EOF
DATABASE_URL=sqlite:///./apex_calculus.db
STELLAR_RPC_URL=$RPC_URL
HORIZON_URL=$HORIZON_URL
CONTRACT_ADDRESS=$CONTRACT_ID
TOKEN_ADDRESS=$TOKEN_ID
NETWORK_PASSPHRASE=$PASSPHRASE
EOF

echo ""
echo "✅ Deployment complete!"
echo "   Network:  $NETWORK"
echo "   Contract: $CONTRACT_ID"
echo "   Token:    $TOKEN_ID"
echo "   Admin:    $ADMIN"
echo ""
echo "Add to frontend/.env.local:"
echo "  NEXT_PUBLIC_CONTRACT_ADDRESS=$CONTRACT_ID"
echo "  NEXT_PUBLIC_TOKEN_ADDRESS=$TOKEN_ID"
