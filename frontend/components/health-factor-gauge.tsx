"use client"

import { Card, CardContent } from "@/components/ui/card"
import { Badge } from "@/components/ui/badge"

interface HealthFactorGaugeProps {
  healthFactor: number
}

export function HealthFactorGauge({ healthFactor }: HealthFactorGaugeProps) {
  const getHealthStatus = (hf: number) => {
    if (hf >= 2.0) return { status: "Excellent", color: "bg-green-500", textColor: "text-green-400" }
    if (hf >= 1.5) return { status: "Good", color: "bg-blue-500", textColor: "text-blue-400" }
    if (hf >= 1.2) return { status: "Moderate", color: "bg-yellow-500", textColor: "text-yellow-400" }
    return { status: "Critical", color: "bg-red-500", textColor: "text-red-400" }
  }

  const healthStatus = getHealthStatus(healthFactor)
  const percentage = Math.min((healthFactor / 3) * 100, 100)

  return (
    <div className="space-y-6">
      <div className="relative pt-6 pb-2">
        <div className="flex items-center justify-between mb-2">
          <span className="text-sm text-slate-400">Health Factor</span>
          <Badge className={healthStatus.textColor + " border-0 bg-opacity-20 bg-slate-800"}>
            {healthStatus.status}
          </Badge>
        </div>
        <div className="h-4 bg-slate-800 rounded-full overflow-hidden">
          <div
            className={`h-full ${healthStatus.color} transition-all duration-500 ease-out`}
            style={{ width: `${percentage}%` }}
          />
        </div>
        <div className="flex justify-between mt-2 text-xs text-slate-400">
          <span>0</span>
          <span className="text-white font-semibold">{healthFactor.toFixed(2)}</span>
          <span>3.0</span>
        </div>
      </div>

      <div className="grid grid-cols-2 gap-4">
        <Card className="bg-slate-800/50 border-slate-700">
          <CardContent className="p-4">
            <div className="text-xs text-slate-400 mb-1">Collateral Ratio</div>
            <div className="text-lg font-semibold text-white">
              {(healthFactor * 100).toFixed(0)}%
            </div>
          </CardContent>
        </Card>
        <Card className="bg-slate-800/50 border-slate-700">
          <CardContent className="p-4">
            <div className="text-xs text-slate-400 mb-1">Liquidation Threshold</div>
            <div className="text-lg font-semibold text-white">1.15</div>
          </CardContent>
        </Card>
      </div>

      <div className="space-y-2">
        <div className="flex items-center justify-between text-sm">
          <span className="text-slate-400">Risk Level</span>
          <span className={healthStatus.textColor + " font-medium"}>{healthStatus.status}</span>
        </div>
        <div className="flex items-center justify-between text-sm">
          <span className="text-slate-400">Safety Buffer</span>
          <span className="text-white font-medium">
            {((healthFactor - 1.15) / healthFactor * 100).toFixed(1)}%
          </span>
        </div>
      </div>
    </div>
  )
}
