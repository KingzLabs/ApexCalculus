from fastapi import FastAPI, WebSocket, WebSocketDisconnect
from fastapi.middleware.cors import CORSMiddleware
from contextlib import asynccontextmanager
import asyncio
from typing import List
from datetime import datetime

from models import PoolMetrics, TrancheData, RebalancingEvent
from database import Database
from rebalancing_engine import RebalancingEngine
from pool_monitor import PoolMonitor

db = Database()
rebalancing_engine = RebalancingEngine()
pool_monitor = PoolMonitor()


@asynccontextmanager
async def lifespan(app: FastAPI):
    await db.connect()
    await pool_monitor.start()
    asyncio.create_task(rebalancing_engine.run_continuous_monitoring())
    yield
    pool_monitor.stop()
    await db.disconnect()


app = FastAPI(
    title="ApexCalculus Backend",
    description="Off-chain tracking engine for ApexCalculus DeFi protocol",
    version="1.0.0",
    lifespan=lifespan,
)

app.add_middleware(
    CORSMiddleware,
    allow_origins=["http://localhost:3000"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)


class ConnectionManager:
    def __init__(self):
        self.active_connections: List[WebSocket] = []

    async def connect(self, websocket: WebSocket):
        await websocket.accept()
        self.active_connections.append(websocket)

    def disconnect(self, websocket: WebSocket):
        self.active_connections.remove(websocket)

    async def broadcast(self, message: dict):
        for connection in self.active_connections:
            try:
                await connection.send_json(message)
            except Exception:
                pass


manager = ConnectionManager()


@app.get("/")
async def root():
    return {
        "message": "ApexCalculus Backend API",
        "status": "operational",
        "timestamp": datetime.utcnow().isoformat(),
    }


@app.get("/api/health")
async def health_check():
    return {"status": "healthy"}


@app.get("/api/pools/metrics", response_model=PoolMetrics)
async def get_pool_metrics():
    return await pool_monitor.get_current_metrics()


@app.get("/api/tranches/{tranche_id}", response_model=TrancheData)
async def get_tranche_data(tranche_id: str):
    return await pool_monitor.get_tranche_data(tranche_id)


@app.get("/api/rebalancing/events", response_model=List[RebalancingEvent])
async def get_rebalancing_events(limit: int = 10):
    return await db.get_recent_rebalancing_events(limit)


@app.post("/api/rebalancing/trigger")
async def trigger_rebalancing():
    result = await rebalancing_engine.check_and_execute()
    return {"status": "triggered", "result": result}


@app.get("/api/collateral/distribution")
async def get_collateral_distribution():
    return await pool_monitor.get_collateral_distribution()


@app.websocket("/ws")
async def websocket_endpoint(websocket: WebSocket):
    await manager.connect(websocket)
    try:
        while True:
            metrics = await pool_monitor.get_current_metrics()
            await websocket.send_json({"type": "pool_metrics", "data": metrics.model_dump()})
            await asyncio.sleep(2)
    except WebSocketDisconnect:
        manager.disconnect(websocket)


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8000)
