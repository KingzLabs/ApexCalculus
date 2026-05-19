"use client"

import { useState, useEffect, useCallback } from "react"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { YieldChart } from "@/components/yield-chart"
import { HealthFactorGauge } from "@/components/health-factor-gauge"
import { TrancheVaults } from "@/components/tranche-vaults"
import { CollateralizationMetrics } from "@/components/collateralization-metrics"
import { Activity, TrendingUp, Shield, Zap, AlertCircle } from "lucide-react"

const API_URL = process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8000"

interface PoolMetrics {
  total_collateral: number
  total_borrowed: number
  utilization_rate: number
  health_factor: number
  global_interest_rate: number
}

interface RebalancingEvent {
  event_id: string
  event_type: string
  from_tranche: string
  to_tranche: string
  amount: number
  reason: string
  executed_at: string
  status: string
}

const EMPTY_METRICS: PoolMetrics = {
  total_collateral: 0,
  total_borrowed: 0,
  utilization_rate: 0,
  health_factor: 0,
  global_interest_rate: 0,
}

function formatUSD(value: number): string {
  if (value >= 1_000_000) return `$${(value / 1_000_000).toFixed(1)}M`
  if (value >= 1_000) return `$${(value / 1_000).toFixed(1)}K`
  return `$${value.toFixed(2)}`
}

function timeAgo(isoDate: string): string {
  const diff = Date.now() - new Date(isoDate).getTime()
  const hours = Math.floor(diff / 3_600_000)
  if (hours < 1) return "< 1 hour ago"
  if (hours < 24) return `${hours} hour${hours > 1 ? "s" : ""} ago`
  return `${Math.floor(hours / 24)} day(s) ago`
}

export default function Home() {
  const [walletAddress, setWalletAddress] = useState<string | null>(null)
  const [walletError, setWalletError] = useState<string | null>(null)
  const [poolMetrics, setPoolMetrics] = useState<PoolMetrics>(EMPTY_METRICS)
  const [rebalancingEvents, setRebalancingEvents] = useState<RebalancingEvent[]>([])
  const [apiError, setApiError] = useState<string | null>(null)

  const fetchMetrics = useCallback(async () => {
    try {
      const res = await fetch(`${API_URL}/api/pools/metrics`)
      if (!res.ok) throw new Error(`HTTP ${res.status}`)
      const data: PoolMetrics = await res.json()
      setPoolMetrics(data)
      setApiError(null)
    } catch (err) {
      setApiError("Backend unavailable — showing cached data")
    }
  }, [])

  const fetchEvents = useCallback(async () => {
    try {
      const res = await fetch(`${API_URL}/api/rebalancing/events?limit=3`)
      if (!res.ok) return
      const data: RebalancingEvent[] = await res.json()
      setRebalancingEvents(data)
    } catch {
      // Non-critical; silently ignore
    }
  }, [])

  useEffect(() => {
    fetchMetrics()
    fetchEvents()
    const interval = setInterval(fetchMetrics, 5_000)
    return () => clearInterval(interval)
  }, [fetchMetrics, fetchEvents])

  const handleConnectWallet = async () => {
    setWalletError(null)
    try {
      // Freighter wallet integration (https://docs.freighter.app)
      // @ts-expect-error — freighter injects window.freighter at runtime
      const freighter = window.freighter
      if (!freighter) {
        setWalletError("Freighter wallet not found. Install it from freighter.app")
        return
      }
      const { address } = await freighter.getAddress()
      setWalletAddress(address)
    } catch (err) {
      setWalletError("Wallet connection failed. Please try again.")
    }
  }

  const handleDisconnect = () => {
    setWalletAddress(null)
    setWalletError(null)
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-950 via-slate-900 to-slate-950">
      {/* Header */}
      <header className="border-b border-slate-800 bg-slate-950/50 backdrop-blur-xl">
        <div className="container mx-auto px-4 py-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center space-x-3">
              <div className="flex h-10 w-10 items-center justify-center rounded-lg bg-gradient-to-br from-blue-500 to-purple-600">
                <Zap className="h-6 w-6 text-white" />
              </div>
              <div>
                <h1 className="text-xl font-bold text-white">ApexCalculus</h1>
                <p className="text-xs text-slate-400">Deep Liquidity Tranching & Fixed-Income DeFi Optimizer</p>
              </div>
            </div>
            <div className="flex flex-col items-end gap-1">
              {walletAddress ? (
                <div className="flex items-center gap-2">
                  <Badge variant="outline" className="text-green-400 border-green-500/30 bg-green-500/10 font-mono text-xs">
                    {walletAddress.slice(0, 6)}…{walletAddress.slice(-4)}
                  </Badge>
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={handleDisconnect}
                    className="border-slate-700 text-slate-300 hover:bg-slate-800"
                  >
                    Disconnect
                  </Button>
                </div>
              ) : (
                <Button
                  onClick={handleConnectWallet}
                  className="bg-gradient-to-r from-blue-500 to-purple-600 hover:from-blue-600 hover:to-purple-700"
                >
                  Connect Wallet
                </Button>
              )}
              {walletError && (
                <p className="text-xs text-red-400 flex items-center gap-1">
                  <AlertCircle className="h-3 w-3" /> {walletError}
                </p>
              )}
            </div>
          </div>
        </div>
      </header>

      {/* Main Content */}
      <main className="container mx-auto px-4 py-8">
        {apiError && (
          <div className="mb-4 flex items-center gap-2 rounded-lg border border-yellow-500/30 bg-yellow-500/10 px-4 py-2 text-sm text-yellow-400">
            <AlertCircle className="h-4 w-4 shrink-0" />
            {apiError}
          </div>
        )}

        {/* Stats Overview */}
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4 mb-8">
          <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-slate-400">Total Collateral</CardTitle>
              <Shield className="h-4 w-4 text-blue-500" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-white">{formatUSD(poolMetrics.total_collateral)}</div>
              <p className="text-xs text-slate-400">Across all tranches</p>
            </CardContent>
          </Card>

          <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-slate-400">Total Borrowed</CardTitle>
              <TrendingUp className="h-4 w-4 text-green-500" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-white">{formatUSD(poolMetrics.total_borrowed)}</div>
              <p className="text-xs text-slate-400">Active loans</p>
            </CardContent>
          </Card>

          <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-slate-400">Utilization Rate</CardTitle>
              <Activity className="h-4 w-4 text-purple-500" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-white">{poolMetrics.utilization_rate.toFixed(1)}%</div>
              <p className="text-xs text-slate-400">Optimal range: 70–85%</p>
            </CardContent>
          </Card>

          <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-slate-400">Health Factor</CardTitle>
              <Zap className="h-4 w-4 text-yellow-500" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-white">{poolMetrics.health_factor.toFixed(2)}</div>
              <p className="text-xs text-slate-400">Safe threshold: &gt;1.5</p>
            </CardContent>
          </Card>
        </div>

        {/* Main Dashboard */}
        <Tabs defaultValue="overview" className="space-y-6">
          <TabsList className="bg-slate-900/50 border-slate-800">
            <TabsTrigger value="overview">Overview</TabsTrigger>
            <TabsTrigger value="tranches">Tranche Vaults</TabsTrigger>
            <TabsTrigger value="yield">Yield Analytics</TabsTrigger>
            <TabsTrigger value="collateral">Collateralization</TabsTrigger>
          </TabsList>

          <TabsContent value="overview" className="space-y-6">
            <div className="grid gap-6 lg:grid-cols-2">
              <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
                <CardHeader>
                  <CardTitle className="text-white">Yield Decay Analysis</CardTitle>
                  <CardDescription className="text-slate-400">
                    Real-time yield performance across all tranches
                  </CardDescription>
                </CardHeader>
                <CardContent>
                  <YieldChart />
                </CardContent>
              </Card>

              <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
                <CardHeader>
                  <CardTitle className="text-white">Pool Health Status</CardTitle>
                  <CardDescription className="text-slate-400">
                    Current collateralization and risk metrics
                  </CardDescription>
                </CardHeader>
                <CardContent>
                  <HealthFactorGauge healthFactor={poolMetrics.health_factor} />
                </CardContent>
              </Card>
            </div>

            <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
              <CardHeader>
                <CardTitle className="text-white">Recent Rebalancing Actions</CardTitle>
                <CardDescription className="text-slate-400">Automatic capital rotation events</CardDescription>
              </CardHeader>
              <CardContent>
                {rebalancingEvents.length === 0 ? (
                  <p className="text-sm text-slate-400">No rebalancing events yet.</p>
                ) : (
                  <div className="space-y-4">
                    {rebalancingEvents.map((event) => (
                      <div
                        key={event.event_id}
                        className="flex items-center justify-between p-3 rounded-lg bg-slate-800/50"
                      >
                        <div className="flex items-center space-x-3">
                          <Badge
                            variant="outline"
                            className="bg-green-500/10 text-green-400 border-green-500/20"
                          >
                            {event.status}
                          </Badge>
                          <span className="text-white capitalize">
                            {event.from_tranche} → {event.to_tranche}
                          </span>
                        </div>
                        <div className="text-right">
                          <div className="text-white font-medium">{formatUSD(event.amount)}</div>
                          <div className="text-xs text-slate-400">{timeAgo(event.executed_at)}</div>
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </CardContent>
            </Card>
          </TabsContent>

          <TabsContent value="tranches">
            <TrancheVaults walletAddress={walletAddress} />
          </TabsContent>

          <TabsContent value="yield">
            <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
              <CardHeader>
                <CardTitle className="text-white">Advanced Yield Analytics</CardTitle>
                <CardDescription className="text-slate-400">
                  Compound interest calculations and projections
                </CardDescription>
              </CardHeader>
              <CardContent>
                <YieldChart />
              </CardContent>
            </Card>
          </TabsContent>

          <TabsContent value="collateral">
            <CollateralizationMetrics metrics={poolMetrics} />
          </TabsContent>
        </Tabs>
      </main>
    </div>
  )
}
