from sqlalchemy import create_engine, Column, String, Float, DateTime, Integer, Text
from sqlalchemy.ext.declarative import declarative_base
from sqlalchemy.orm import sessionmaker
from datetime import datetime
import uuid
from typing import List, Optional

from models import RebalancingEvent, RebalancingEventType, TrancheTier

Base = declarative_base()

class RebalancingEventDB(Base):
    __tablename__ = "rebalancing_events"
    
    event_id = Column(String, primary_key=True)
    event_type = Column(String)
    from_tranche = Column(String)
    to_tranche = Column(String)
    amount = Column(Float)
    reason = Column(Text)
    executed_at = Column(DateTime)
    status = Column(String)

class PoolMetricsDB(Base):
    __tablename__ = "pool_metrics_history"
    
    id = Column(Integer, primary_key=True, autoincrement=True)
    total_collateral = Column(Float)
    total_borrowed = Column(Float)
    utilization_rate = Column(Float)
    health_factor = Column(Float)
    global_interest_rate = Column(Float)
    timestamp = Column(DateTime)

class Database:
    def __init__(self):
        self.engine = None
        self.SessionLocal = None
    
    async def connect(self):
        """Initialize database connection"""
        # Using SQLite for simplicity, can be replaced with PostgreSQL
        self.engine = create_engine("sqlite:///./apex_calculus.db", echo=False)
        Base.metadata.create_all(bind=self.engine)
        self.SessionLocal = sessionmaker(autocommit=False, autoflush=False, bind=self.engine)
    
    async def disconnect(self):
        """Close database connection"""
        if self.engine:
            self.engine.dispose()
    
    def get_session(self):
        """Get database session"""
        return self.SessionLocal()
    
    async def save_rebalancing_event(self, event: RebalancingEvent):
        """Save a rebalancing event to the database"""
        session = self.get_session()
        try:
            db_event = RebalancingEventDB(
                event_id=event.event_id,
                event_type=event.event_type.value,
                from_tranche=event.from_tranche.value,
                to_tranche=event.to_tranche.value,
                amount=event.amount,
                reason=event.reason,
                executed_at=event.executed_at,
                status=event.status
            )
            session.add(db_event)
            session.commit()
        finally:
            session.close()
    
    async def get_recent_rebalancing_events(self, limit: int = 10) -> List[RebalancingEvent]:
        """Get recent rebalancing events from the database"""
        session = self.get_session()
        try:
            events = session.query(RebalancingEventDB).order_by(
                RebalancingEventDB.executed_at.desc()
            ).limit(limit).all()
            
            return [
                RebalancingEvent(
                    event_id=event.event_id,
                    event_type=RebalancingEventType(event.event_type),
                    from_tranche=TrancheTier(event.from_tranche),
                    to_tranche=TrancheTier(event.to_tranche),
                    amount=event.amount,
                    reason=event.reason,
                    executed_at=event.executed_at,
                    status=event.status
                )
                for event in events
            ]
        finally:
            session.close()
    
    async def save_pool_metrics(self, metrics):
        """Save pool metrics snapshot for historical analysis"""
        session = self.get_session()
        try:
            db_metrics = PoolMetricsDB(
                total_collateral=metrics.total_collateral,
                total_borrowed=metrics.total_borrowed,
                utilization_rate=metrics.utilization_rate,
                health_factor=metrics.health_factor,
                global_interest_rate=metrics.global_interest_rate,
                timestamp=datetime.utcnow()
            )
            session.add(db_metrics)
            session.commit()
        finally:
            session.close()
