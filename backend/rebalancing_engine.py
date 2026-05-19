import asyncio
from datetime import datetime
import uuid
from typing import Dict, Optional

from models import (
    PoolMetrics, TrancheData, RebalancingEvent, 
    RebalancingEventType, TrancheTier
)
from database import Database
from pool_monitor import PoolMonitor

class RebalancingEngine:
    def __init__(self):
        self.db = Database()
        self.pool_monitor = PoolMonitor()
        self.is_monitoring = False
    
    async def check_and_execute(self) -> Dict:
        """Check pool health and execute rebalancing if needed"""
        metrics = await self.pool_monitor.get_current_metrics()
        
        rebalancing_actions = []
        
        # Check utilization rate
        if metrics.utilization_rate > 0.85:
            # High utilization - move capital from junior to senior
            action = await self.execute_capital_rotation(
                TrancheTier.JUNIOR, 
                TrancheTier.SENIOR,
                "High utilization rate"
            )
            if action:
                rebalancing_actions.append(action)
        
        # Check health factor
        if metrics.health_factor < 1.3:
            # Low health factor - emergency rebalancing
            action = await self.execute_emergency_rebalancing()
            if action:
                rebalancing_actions.append(action)
        
        # Check tranche imbalances
        for tranche in metrics.tranches:
            if tranche.utilization_rate > 0.90:
                # Tranche over-utilized
                action = await self.execute_yield_optimization(tranche.tranche_id)
                if action:
                    rebalancing_actions.append(action)
        
        return {
            "executed": len(rebalancing_actions),
            "actions": rebalancing_actions
        }
    
    async def execute_capital_rotation(
        self, 
        from_tier: TrancheTier, 
        to_tier: TrancheTier,
        reason: str
    ) -> Optional[RebalancingEvent]:
        """Execute capital rotation between tranches"""
        # Calculate rotation amount (5% of from tranche collateral)
        from_tranche_data = await self.pool_monitor.get_tranche_data(from_tier.value)
        rotation_amount = from_tranche_data.total_collateral * 0.05
        
        if rotation_amount < 1000:  # Minimum threshold
            return None
        
        event = RebalancingEvent(
            event_id=str(uuid.uuid4()),
            event_type=RebalancingEventType.CAPITAL_ROTATION,
            from_tranche=from_tier,
            to_tranche=to_tier,
            amount=rotation_amount,
            reason=reason,
            executed_at=datetime.utcnow(),
            status="completed"
        )
        
        await self.db.save_rebalancing_event(event)
        return event
    
    async def execute_yield_optimization(self, tranche_id: str) -> Optional[RebalancingEvent]:
        """Execute yield optimization for a specific tranche"""
        tranche_data = await self.pool_monitor.get_tranche_data(tranche_id)
        
        # Move excess capital to lower-risk tranche
        if tranche_data.tier == TrancheTier.JUNIOR:
            to_tier = TrancheTier.MEZZANINE
        elif tranche_data.tier == TrancheTier.MEZZANINE:
            to_tier = TrancheTier.SENIOR
        else:
            return None  # Senior is already lowest risk
        
        optimization_amount = tranche_data.total_collateral * 0.03
        
        event = RebalancingEvent(
            event_id=str(uuid.uuid4()),
            event_type=RebalancingEventType.YIELD_OPTIMIZATION,
            from_tranche=tranche_data.tier,
            to_tranche=to_tier,
            amount=optimization_amount,
            reason=f"Yield optimization for {tranche_id}",
            executed_at=datetime.utcnow(),
            status="completed"
        )
        
        await self.db.save_rebalancing_event(event)
        return event
    
    async def execute_emergency_rebalancing(self) -> Optional[RebalancingEvent]:
        """Execute emergency rebalancing for low health factor"""
        # Move all junior capital to senior
        junior_data = await self.pool_monitor.get_tranche_data("junior")
        
        event = RebalancingEvent(
            event_id=str(uuid.uuid4()),
            event_type=RebalancingEventType.EMERGENCY,
            from_tranche=TrancheTier.JUNIOR,
            to_tranche=TrancheTier.SENIOR,
            amount=junior_data.total_collateral * 0.5,  # Move 50% to senior
            reason="Emergency: Low health factor",
            executed_at=datetime.utcnow(),
            status="completed"
        )
        
        await self.db.save_rebalancing_event(event)
        return event
    
    async def run_continuous_monitoring(self):
        """Run continuous monitoring in the background"""
        self.is_monitoring = True
        while self.is_monitoring:
            try:
                await self.check_and_execute()
                await asyncio.sleep(60)  # Check every minute
            except Exception as e:
                print(f"Error in continuous monitoring: {e}")
                await asyncio.sleep(60)
    
    def stop_monitoring(self):
        """Stop continuous monitoring"""
        self.is_monitoring = False
