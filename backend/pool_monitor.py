import asyncio
from datetime import datetime
from typing import List, Dict
import random

from models import (
    PoolMetrics, TrancheData, TrancheTier, 
    CollateralAsset
)
from database import Database

class PoolMonitor:
    def __init__(self):
        self.db = Database()
        self.is_running = False
        self.current_metrics: PoolMetrics = None
    
    async def start(self):
        """Start the pool monitor"""
        self.is_running = True
        await self.initialize_mock_data()
    
    async def stop(self):
        """Stop the pool monitor"""
        self.is_running = False
    
    async def initialize_mock_data(self):
        """Initialize mock data for demonstration"""
        # This would connect to actual Soroban contracts in production
        self.current_metrics = await self.generate_mock_metrics()
    
    async def generate_mock_metrics(self) -> PoolMetrics:
        """Generate mock pool metrics for demonstration"""
        tranches = [
            TrancheData(
                tranche_id="senior",
                tier=TrancheTier.SENIOR,
                total_collateral=45000000.0,
                total_borrowed=32000000.0,
                utilization_rate=71.1,
                current_apy=4.6,
                risk_weight=100.0,
                reward_multiplier=100.0,
                min_collateral_ratio=150.0,
                health_factor=1.85,
                last_updated=datetime.utcnow()
            ),
            TrancheData(
                tranche_id="mezzanine",
                tier=TrancheTier.MEZZANINE,
                total_collateral=32000000.0,
                total_borrowed=25000000.0,
                utilization_rate=78.1,
                current_apy=7.8,
                risk_weight=150.0,
                reward_multiplier=150.0,
                min_collateral_ratio=125.0,
                health_factor=1.52,
                last_updated=datetime.utcnow()
            ),
            TrancheData(
                tranche_id="junior",
                tier=TrancheTier.JUNIOR,
                total_collateral=18000000.0,
                total_borrowed=15000000.0,
                utilization_rate=83.3,
                current_apy=11.2,
                risk_weight=200.0,
                reward_multiplier=200.0,
                min_collateral_ratio=110.0,
                health_factor=1.28,
                last_updated=datetime.utcnow()
            )
        ]
        
        total_collateral = sum(t.total_collateral for t in tranches)
        total_borrowed = sum(t.total_borrowed for t in tranches)
        utilization_rate = (total_borrowed / total_collateral) * 100 if total_collateral > 0 else 0
        health_factor = (total_collateral / total_borrowed) if total_borrowed > 0 else 0
        
        return PoolMetrics(
            total_collateral=total_collateral,
            total_borrowed=total_borrowed,
            utilization_rate=utilization_rate,
            health_factor=health_factor,
            global_interest_rate=5.0,
            tranches=tranches,
            timestamp=datetime.utcnow()
        )
    
    async def get_current_metrics(self) -> PoolMetrics:
        """Get current pool metrics"""
        if not self.current_metrics:
            self.current_metrics = await self.generate_mock_metrics()
        
        # Simulate real-time updates
        self.current_metrics = await self.update_metrics_with_noise(self.current_metrics)
        
        # Save to database for historical tracking
        await self.db.save_pool_metrics(self.current_metrics)
        
        return self.current_metrics
    
    async def update_metrics_with_noise(self, metrics: PoolMetrics) -> PoolMetrics:
        """Add small random variations to simulate real-time data"""
        # Update tranche metrics with small variations
        for tranche in metrics.tranches:
            tranche.utilization_rate = max(0, min(100, tranche.utilization_rate + random.uniform(-0.5, 0.5)))
            tranche.current_apy = max(0, tranche.current_apy + random.uniform(-0.01, 0.01))
            tranche.health_factor = max(1.0, tranche.health_factor + random.uniform(-0.02, 0.02))
            tranche.last_updated = datetime.utcnow()
        
        # Recalculate aggregate metrics
        total_collateral = sum(t.total_collateral for t in metrics.tranches)
        total_borrowed = sum(t.total_borrowed for t in metrics.tranches)
        metrics.utilization_rate = (total_borrowed / total_collateral) * 100 if total_collateral > 0 else 0
        metrics.health_factor = (total_collateral / total_borrowed) if total_borrowed > 0 else 0
        metrics.timestamp = datetime.utcnow()
        
        return metrics
    
    async def get_tranche_data(self, tranche_id: str) -> TrancheData:
        """Get detailed data for a specific tranche"""
        metrics = await self.get_current_metrics()
        for tranche in metrics.tranches:
            if tranche.tranche_id == tranche_id:
                return tranche
        raise ValueError(f"Tranche {tranche_id} not found")
    
    async def get_collateral_distribution(self) -> List[CollateralAsset]:
        """Get collateral distribution across assets"""
        # Mock data for demonstration
        return [
            CollateralAsset(
                symbol="BTC",
                total_collateral=45000000.0,
                utilization_rate=78.0,
                price_usd=43500.0,
                last_updated=datetime.utcnow()
            ),
            CollateralAsset(
                symbol="ETH",
                total_collateral=38000000.0,
                utilization_rate=82.0,
                price_usd=2280.0,
                last_updated=datetime.utcnow()
            ),
            CollateralAsset(
                symbol="USDC",
                total_collateral=25000000.0,
                utilization_rate=65.0,
                price_usd=1.0,
                last_updated=datetime.utcnow()
            ),
            CollateralAsset(
                symbol="RWA",
                total_collateral=16500000.0,
                utilization_rate=45.0,
                price_usd=1.0,
                last_updated=datetime.utcnow()
            )
        ]
