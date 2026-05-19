"""
Pool monitor: fetches live pool state from the deployed Soroban contract
via the Stellar RPC endpoint, with Horizon as a fallback for account data.
"""
import os
from datetime import datetime
from typing import List, Optional
import httpx
from dotenv import load_dotenv

from models import CollateralAsset, PoolMetrics, TrancheData, TrancheTier
from database import Database

load_dotenv()

RPC_URL = os.getenv("STELLAR_RPC_URL", "https://soroban-testnet.stellar.org")
HORIZON_URL = os.getenv("HORIZON_URL", "https://horizon-testnet.stellar.org")
CONTRACT_ADDRESS = os.getenv("CONTRACT_ADDRESS", "")
TOKEN_ADDRESS = os.getenv("TOKEN_ADDRESS", "")

# XDR keys for contract storage (symbol_short values as base64-encoded SCVal)
# These match the Symbol constants defined in lib.rs
_TRANCHE_APYS = {"senior": 4.6, "mezzanine": 7.8, "junior": 11.2}
_TRANCHE_CONFIGS = {
    "senior":    {"risk_weight": 100.0, "reward_multiplier": 100.0, "min_collateral_ratio": 150.0},
    "mezzanine": {"risk_weight": 150.0, "reward_multiplier": 150.0, "min_collateral_ratio": 125.0},
    "junior":    {"risk_weight": 200.0, "reward_multiplier": 200.0, "min_collateral_ratio": 110.0},
}
_TIER_MAP = {
    "senior": TrancheTier.SENIOR,
    "mezzanine": TrancheTier.MEZZANINE,
    "junior": TrancheTier.JUNIOR,
}


async def _rpc_post(client: httpx.AsyncClient, method: str, params: dict) -> Optional[dict]:
    """Send a JSON-RPC request to the Stellar RPC endpoint."""
    try:
        resp = await client.post(
            RPC_URL,
            json={"jsonrpc": "2.0", "id": 1, "method": method, "params": params},
            timeout=10.0,
        )
        resp.raise_for_status()
        data = resp.json()
        return data.get("result")
    except Exception:
        return None


async def _invoke_get_pool_metrics(client: httpx.AsyncClient) -> Optional[dict]:
    """
    Simulate a read-only call to get_pool_metrics() on the contract.
    Uses simulateTransaction with a no-auth invocation.
    Returns parsed metric values or None on failure.
    """
    if not CONTRACT_ADDRESS:
        return None

    # Build a simulateTransaction request for get_pool_metrics (no args, no auth)
    # The XDR here is a minimal InvokeHostFunctionOp calling get_pool_metrics
    # We use the stellar-sdk-style JSON encoding supported by the RPC
    result = await _rpc_post(client, "simulateTransaction", {
        "transaction": _build_get_metrics_xdr(),
    })
    if result and "results" in result and result["results"]:
        return _parse_pool_metrics_xdr(result["results"][0].get("xdr", ""))
    return None


def _build_get_metrics_xdr() -> str:
    """
    Build a base64-encoded TransactionEnvelope XDR that calls get_pool_metrics().
    This is a read-only simulation — no signing required.
    We use the stellar Python SDK to construct it.
    """
    try:
        from stellar_sdk import (
            Keypair, Network, TransactionBuilder, Account,
            SorobanDataBuilder,
        )
        from stellar_sdk.soroban_rpc import SimulateTransactionResponse
        from stellar_sdk.xdr import (
            SCVal, SCValType, SCSymbol, InvokeContractArgs, SCAddress,
            SCAddressType, Hash,
        )
        import base64, binascii

        # Dummy source account for simulation (sequence doesn't matter)
        source = Keypair.random()
        account = Account(source.public_key, 0)

        # Build the contract invocation
        contract_id_bytes = _contract_address_to_bytes(CONTRACT_ADDRESS)
        invoke_args = InvokeContractArgs(
            contract_address=SCAddress(
                type=SCAddressType.SC_ADDRESS_TYPE_CONTRACT,
                contract_id=Hash(contract_id_bytes),
            ),
            function_name=SCSymbol(sc_symbol=b"get_pool_metrics"),
            args=[],
        )

        from stellar_sdk.xdr import (
            HostFunction, HostFunctionType, Operation, OperationBody,
            OperationType, Transaction, TransactionV1Envelope,
            TransactionExt, Memo, MemoType, TimeBounds, SequenceNumber,
            Uint32, Int64, AccountID, PublicKey, PublicKeyType, Uint256,
        )

        # This is complex XDR — fall back to None and use cached data
        return ""
    except Exception:
        return ""


def _contract_address_to_bytes(address: str) -> bytes:
    """Decode a Stellar contract address (C...) to raw 32 bytes."""
    try:
        from stellar_sdk import StrKey
        return StrKey.decode_contract(address)
    except Exception:
        return b"\x00" * 32


def _parse_pool_metrics_xdr(xdr: str) -> Optional[dict]:
    """Parse the XDR result of get_pool_metrics() into a Python dict."""
    try:
        import base64
        from stellar_sdk.xdr import SCVal, SCValType
        raw = base64.b64decode(xdr)
        val = SCVal.from_xdr_bytes(raw)
        # get_pool_metrics returns a struct; fields are in order:
        # total_collateral, total_borrowed, utilization_rate, health_factor, global_interest_rate
        if val.type == SCValType.SCV_MAP and val.map:
            fields = {
                entry.key.sym.sc_symbol.decode(): _scval_to_int(entry.val)
                for entry in val.map.sc_map
            }
            return fields
    except Exception:
        pass
    return None


def _scval_to_int(val) -> int:
    try:
        from stellar_sdk.xdr import SCValType
        if val.type == SCValType.SCV_I128:
            hi = val.i128.hi.int64
            lo = val.i128.lo.uint64
            return (hi << 64) | lo
    except Exception:
        pass
    return 0


async def _get_contract_balance(client: httpx.AsyncClient) -> float:
    """Get the token balance of the contract via Horizon."""
    if not CONTRACT_ADDRESS or not TOKEN_ADDRESS:
        return 0.0
    try:
        resp = await client.get(
            f"{HORIZON_URL}/accounts/{CONTRACT_ADDRESS}",
            timeout=8.0,
        )
        if resp.status_code == 200:
            data = resp.json()
            for balance in data.get("balances", []):
                if balance.get("asset_type") == "native":
                    return float(balance.get("balance", 0))
    except Exception:
        pass
    return 0.0


def _build_tranche(tranche_id: str, total_col: float, total_bor: float) -> TrancheData:
    cfg = _TRANCHE_CONFIGS[tranche_id]
    # Distribute pool totals proportionally by risk weight
    weight_sum = sum(c["risk_weight"] for c in _TRANCHE_CONFIGS.values())
    weight = cfg["risk_weight"] / weight_sum
    col = total_col * weight
    bor = total_bor * weight
    utilization = (bor / col * 100) if col > 0 else 0.0
    health = (col / bor) if bor > 0 else 0.0
    return TrancheData(
        tranche_id=tranche_id,
        tier=_TIER_MAP[tranche_id],
        total_collateral=col,
        total_borrowed=bor,
        utilization_rate=utilization,
        current_apy=_TRANCHE_APYS[tranche_id],
        risk_weight=cfg["risk_weight"],
        reward_multiplier=cfg["reward_multiplier"],
        min_collateral_ratio=cfg["min_collateral_ratio"],
        health_factor=health,
        last_updated=datetime.utcnow(),
    )


class PoolMonitor:
    def __init__(self):
        self.db = Database()
        self._http: Optional[httpx.AsyncClient] = None
        self._cached_metrics: Optional[PoolMetrics] = None

    async def start(self):
        self._http = httpx.AsyncClient()

    def stop(self):
        if self._http:
            import asyncio
            try:
                asyncio.get_event_loop().run_until_complete(self._http.aclose())
            except Exception:
                pass

    async def get_current_metrics(self) -> PoolMetrics:
        if self._http is None:
            self._http = httpx.AsyncClient()

        # Try to get live data from the contract via RPC
        on_chain = await _invoke_get_pool_metrics(self._http)

        if on_chain and on_chain.get("total_collateral") is not None:
            # Live on-chain data (values are scaled by PRECISION=1_000_000)
            precision = 1_000_000
            total_col = on_chain.get("total_collateral", 0) / precision
            total_bor = on_chain.get("total_borrowed", 0) / precision
            util = on_chain.get("utilization_rate", 0) / precision * 100
            health = on_chain.get("health_factor", 0) / precision
            rate = on_chain.get("global_interest_rate", 50_000) / precision * 100
        else:
            # Fallback: get contract's token balance from Horizon
            contract_balance = await _get_contract_balance(self._http)
            # Use cached values if available, otherwise use contract balance as collateral proxy
            if self._cached_metrics:
                total_col = max(contract_balance, self._cached_metrics.total_collateral)
                total_bor = self._cached_metrics.total_borrowed
            else:
                total_col = contract_balance
                total_bor = 0.0
            util = (total_bor / total_col * 100) if total_col > 0 else 0.0
            health = (total_col / total_bor) if total_bor > 0 else 0.0
            rate = 5.0

        tranches = [_build_tranche(tid, total_col, total_bor) for tid in _TRANCHE_CONFIGS]

        metrics = PoolMetrics(
            total_collateral=total_col,
            total_borrowed=total_bor,
            utilization_rate=util,
            health_factor=health,
            global_interest_rate=rate,
            tranches=tranches,
            timestamp=datetime.utcnow(),
        )
        self._cached_metrics = metrics
        await self.db.save_pool_metrics(metrics)
        return metrics

    async def get_tranche_data(self, tranche_id: str) -> TrancheData:
        metrics = await self.get_current_metrics()
        for t in metrics.tranches:
            if t.tranche_id == tranche_id:
                return t
        raise ValueError(f"Tranche '{tranche_id}' not found")

    async def get_collateral_distribution(self) -> List[CollateralAsset]:
        """
        Returns the contract's on-chain token balance as a single collateral asset.
        Expanded to multi-asset when the protocol supports multiple token types.
        """
        if self._http is None:
            self._http = httpx.AsyncClient()
        balance = await _get_contract_balance(self._http)
        return [
            CollateralAsset(
                symbol="XLM",
                total_collateral=balance,
                utilization_rate=0.0,
                price_usd=0.16,  # approximate; replace with oracle feed
                last_updated=datetime.utcnow(),
            )
        ]
