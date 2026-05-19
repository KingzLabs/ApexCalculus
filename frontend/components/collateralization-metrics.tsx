"use client"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Badge } from "@/components/ui/badge"
import { BarChart, Bar, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, Cell } from "recharts"

interface PoolMetrics {
  total_collateral: number
  total_borrowed: number
  utilization_rate: number
  health_factor: number
  global_interest_rate: number
}

interface CollateralizationMetricsProps {
  metrics: PoolMetrics
}

const collateralData = [
  { name: "BTC", collateral: 45_000_000, utilization: 78 },
  { name: "ETH", collateral: 38_000_000, utilization: 82 },
  { name: "USDC", collateral: 25_000_000, utilization: 65 },
  { name: "RWA", collateral: 16_500_000, utilization: 45 },
]

const COLORS = ["#3b82f6", "#8b5cf6", "#06b6d4", "#f59e0b"]

function formatUSD(value: number): string {
  if (value >= 1_000_000) return `$${(value / 1_000_000).toFixed(1)}M`
  if (value >= 1_000) return `$${(value / 1_000).toFixed(1)}K`
  return `$${value.toFixed(2)}`
}

export function CollateralizationMetrics({ metrics }: CollateralizationMetricsProps) {
  const avgCollateralRatio =
    metrics.total_borrowed > 0
      ? ((metrics.total_collateral / metrics.total_borrowed) * 100).toFixed(0)
      : "—"

  return (
    <div className="space-y-6">
      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
        <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
          <CardHeader className="pb-2">
            <CardTitle className="text-sm font-medium text-slate-400">Total Collateral</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold text-white">{formatUSD(metrics.total_collateral)}</div>
            <p className="text-xs text-slate-400 mt-1">Across all assets</p>
          </CardContent>
        </Card>

        <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
          <CardHeader className="pb-2">
            <CardTitle className="text-sm font-medium text-slate-400">Total Borrowed</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold text-white">{formatUSD(metrics.total_borrowed)}</div>
            <p className="text-xs text-slate-400 mt-1">Active loans</p>
          </CardContent>
        </Card>

        <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
          <CardHeader className="pb-2">
            <CardTitle className="text-sm font-medium text-slate-400">Avg. Collateral Ratio</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold text-white">{avgCollateralRatio}%</div>
            <p className="text-xs text-slate-400 mt-1">Healthy range: &gt;120%</p>
          </CardContent>
        </Card>

        <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
          <CardHeader className="pb-2">
            <CardTitle className="text-sm font-medium text-slate-400">Global Interest Rate</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="text-2xl font-bold text-white">{metrics.global_interest_rate.toFixed(1)}%</div>
            <p className="text-xs text-slate-400 mt-1">Annual base rate</p>
          </CardContent>
        </Card>
      </div>

      <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
        <CardHeader>
          <CardTitle className="text-white">Collateral Distribution</CardTitle>
          <CardDescription className="text-slate-400">
            Breakdown by asset type and utilization rates
          </CardDescription>
        </CardHeader>
        <CardContent>
          <ResponsiveContainer width="100%" height={300}>
            <BarChart data={collateralData}>
              <CartesianGrid strokeDasharray="3 3" stroke="#334155" />
              <XAxis dataKey="name" stroke="#94a3b8" />
              <YAxis stroke="#94a3b8" tickFormatter={(v) => `$${(v / 1_000_000).toFixed(0)}M`} />
              <Tooltip
                contentStyle={{ backgroundColor: "#0f172a", border: "1px solid #334155", borderRadius: "8px" }}
                formatter={(value: number) => [`$${(value / 1_000_000).toFixed(2)}M`, "Collateral"]}
              />
              <Bar dataKey="collateral" radius={[8, 8, 0, 0]}>
                {collateralData.map((_, index) => (
                  <Cell key={`cell-${index}`} fill={COLORS[index % COLORS.length]} />
                ))}
              </Bar>
            </BarChart>
          </ResponsiveContainer>
        </CardContent>
      </Card>

      <Card className="bg-slate-900/50 border-slate-800 backdrop-blur">
        <CardHeader>
          <CardTitle className="text-white">Asset Utilization Rates</CardTitle>
          <CardDescription className="text-slate-400">
            Current borrowing activity per collateral type
          </CardDescription>
        </CardHeader>
        <CardContent>
          <div className="space-y-4">
            {collateralData.map((asset, index) => (
              <div key={asset.name} className="space-y-2">
                <div className="flex items-center justify-between">
                  <div className="flex items-center space-x-2">
                    <div
                      className="w-3 h-3 rounded-full"
                      style={{ backgroundColor: COLORS[index % COLORS.length] }}
                    />
                    <span className="text-sm font-medium text-white">{asset.name}</span>
                  </div>
                  <div className="flex items-center space-x-2">
                    <span className="text-sm text-slate-400">${(asset.collateral / 1_000_000).toFixed(1)}M</span>
                    <Badge
                      variant="outline"
                      className={
                        asset.utilization > 80
                          ? "text-red-400 border-red-500/20 bg-red-500/10"
                          : asset.utilization > 60
                          ? "text-yellow-400 border-yellow-500/20 bg-yellow-500/10"
                          : "text-green-400 border-green-500/20 bg-green-500/10"
                      }
                    >
                      {asset.utilization}%
                    </Badge>
                  </div>
                </div>
                <div className="h-2 bg-slate-800 rounded-full overflow-hidden">
                  <div
                    className="h-full transition-all duration-500 ease-out rounded-full"
                    style={{
                      width: `${asset.utilization}%`,
                      backgroundColor: COLORS[index % COLORS.length],
                    }}
                  />
                </div>
              </div>
            ))}
          </div>
        </CardContent>
      </Card>
    </div>
  )
}
