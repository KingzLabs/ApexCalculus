"use client"

import { useState, useEffect } from "react"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { YieldChart } from "@/components/yield-chart"
import { HealthFactorGauge } from "@/components/health-factor-gauge"
import { TrancheVaults } from "@/components/tranche-vaults"
import { CollateralizationMetrics } from "@/components/collateralization-metrics"
import { Activity, TrendingUp, Shield, Zap } from "lucide-react"

export default function Home() {
  const [isConnected, setIsConnected] = useState(false)
  const [poolMetrics, setPoolMetrics] = useState({
    totalCollateral: 0,
    totalBorrowed: 0,
    utilizationRate: 0,
    healthFactor: 0,
    globalInterestRate: 0,
  })

  useEffect(() => {
    // Simulate real-time data updates
    const interval = setInterval(() => {
      setPoolMetrics(prev => ({
        ...prev,
        utilizationRate: Math.min(95, prev.utilizationRate + Math.random() * 2 - 1),
        healthFactor: Math.max(1.1, prev.healthFactor + Math.random() * 0.1 - 0.05),
      }))
    }, 3000)

    return () => clearInterval(interval)
  }, [])

  const handleConnect = () => {
    setIsConnected(true)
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
            <Button
              onClick={handleConnect}
              className="bg-gradient-to-r from-blue-500 to-purple-600 hover:from-blue-600 hover:to-purple-700"
            >
              {isConnected ? "Connected" : "Connect Wallet"}
            </Button>
          </div>
        </div>
      </header>

      {/* Main Content */}
      <main className="container mx-auto px-4 py-8">
        {/* Stats Overview */}
        <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4 mb-8">
          <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-slate-400">Total Collateral</CardTitle>
              <Shield className="h-4 w-4 text-blue-500" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-white">$124.5M</div>
              <p className="text-xs text-slate-400">+12.5% from last month</p>
            </CardContent>
          </Card>

          <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-slate-400">Total Borrowed</CardTitle>
              <TrendingUp className="h-4 w-4 text-green-500" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-white">$89.2M</div>
              <p className="text-xs text-slate-400">+8.3% from last month</p>
            </CardContent>
          </Card>

          <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-slate-400">Utilization Rate</CardTitle>
              <Activity className="h-4 w-4 text-purple-500" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-white">{poolMetrics.utilizationRate.toFixed(1)}%</div>
              <p className="text-xs text-slate-400">Optimal range: 70-85%</p>
            </CardContent>
          </Card>

          <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-slate-400">Health Factor</CardTitle>
              <Zap className="h-4 w-4 text-yellow-500" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold text-white">{poolMetrics.healthFactor.toFixed(2)}</div>
              <p className="text-xs text-slate-400">Safe threshold: >1.5</p>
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
                  <HealthFactorGauge healthFactor={poolMetrics.healthFactor} />
                </CardContent>
              </Card>
            </div>

            <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
              <CardHeader>
                <CardTitle className="text-white">Recent Rebalancing Actions</CardTitle>
                <CardDescription className="text-slate-400">
                  Automatic capital rotation events
                </CardDescription>
              </CardHeader>
              <CardContent>
                <div className="space-y-4">
                  {[
                    { action: "Junior → Senior", amount: "$2.5M", time: "2 hours ago", status: "completed" },
                    { action: "Mezzanine → Senior", amount: "$1.8M", time: "5 hours ago", status: "completed" },
                    { action: "Junior → Mezzanine", amount: "$3.2M", time: "1 day ago", status: "completed" },
                  ].map((event, i) => (
                    <div key={i} className="flex items-center justify-between p-3 rounded-lg bg-slate-800/50">
                      <div className="flex items-center space-x-3">
                        <Badge variant="outline" className="bg-green-500/10 text-green-400 border-green-500/20">
                          {event.status}
                        </Badge>
                        <span className="text-white">{event.action}</span>
                      </div>
                      <div className="text-right">
                        <div className="text-white font-medium">{event.amount}</div>
                        <div className="text-xs text-slate-400">{event.time}</div>
                      </div>
                    </div>
                  ))}
                </div>
              </CardContent>
            </Card>
          </TabsContent>

          <TabsContent value="tranches">
            <TrancheVaults />
          </TabsContent>

          <TabsContent value="yield">
            <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
              <CardHeader>
                <CardTitle className="text-white">Advanced Yield Analytics</CardTitle>
                <CardDescription className="text-slate-400">
                  Detailed compound interest calculations and projections
                </CardDescription>
              </CardHeader>
              <CardContent>
                <YieldChart />
              </CardContent>
            </Card>
          </TabsContent>

          <TabsContent value="collateral">
            <CollateralizationMetrics />
          </TabsContent>
        </Tabs>
      </main>
    </div>
  )
}
