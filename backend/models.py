from pydantic import BaseModel, Field
from typing import Optional, List
from datetime import datetime
from enum import Enum

class TrancheTier(str, Enum):
    SENIOR = "senior"
    MEZZANINE = "mezzanine"
    JUNIOR = "junior"

class TrancheData(BaseModel):
    tranche_id: str
    tier: TrancheTier
    total_collateral: float
    total_borrowed: float
    utilization_rate: float
    current_apy: float
    risk_weight: float
    reward_multiplier: float
    min_collateral_ratio: float
    health_factor: float
    last_updated: datetime

class PoolMetrics(BaseModel):
    total_collateral: float
    total_borrowed: float
    utilization_rate: float
    health_factor: float
    global_interest_rate: float
    tranches: List[TrancheData]
    timestamp: datetime

class CollateralAsset(BaseModel):
    symbol: str
    total_collateral: float
    utilization_rate: float
    price_usd: float
    last_updated: datetime

class RebalancingEventType(str, Enum):
    CAPITAL_ROTATION = "capital_rotation"
    YIELD_OPTIMIZATION = "yield_optimization"
    RISK_MITIGATION = "risk_mitigation"
    EMERGENCY = "emergency"

class RebalancingEvent(BaseModel):
    event_id: str
    event_type: RebalancingEventType
    from_tranche: TrancheTier
    to_tranche: TrancheTier
    amount: float
    reason: str
    executed_at: datetime
    status: str

class VaultPosition(BaseModel):
    position_id: str
    user_address: str
    tranche_tier: TrancheTier
    collateral_amount: float
    borrowed_amount: float
    health_factor: float
    accumulated_yield: float
    last_update_timestamp: datetime

class HealthAlert(BaseModel):
    alert_id: str
    severity: str
    tranche_tier: TrancheTier
    message: str
    health_factor: float
    timestamp: datetime
