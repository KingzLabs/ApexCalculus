"use client"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Shield, TrendingUp, AlertTriangle } from "lucide-react"

interface TrancheVaultsProps {
  walletAddress: string | null
}

const tranches = [
  {
    id: "senior",
    name: "Senior Tranche",
    icon: Shield,
    color: "text-blue-400",
    bgColor: "bg-blue-500/10",
    borderColor: "border-blue-500/20",
    apy: 4.6,
    totalDeposited: 45_000_000,
    riskLevel: "Low",
    collateralRatio: 150,
    minDeposit: 1_000,
  },
  {
    id: "mezzanine",
    name: "Mezzanine Tranche",
    icon: TrendingUp,
    color: "text-purple-400",
    bgColor: "bg-purple-500/10",
    borderColor: "border-purple-500/20",
    apy: 7.8,
    totalDeposited: 32_000_000,
    riskLevel: "Medium",
    collateralRatio: 125,
    minDeposit: 500,
  },
  {
    id: "junior",
    name: "Junior Tranche",
    icon: AlertTriangle,
    color: "text-amber-400",
    bgColor: "bg-amber-500/10",
    borderColor: "border-amber-500/20",
    apy: 11.2,
    totalDeposited: 18_000_000,
    riskLevel: "High",
    collateralRatio: 110,
    minDeposit: 100,
  },
]

export function TrancheVaults({ walletAddress }: TrancheVaultsProps) {
  return (
    <div className="space-y-4">
      {!walletAddress && (
        <div className="rounded-lg border border-yellow-500/30 bg-yellow-500/10 px-4 py-3 text-sm text-yellow-400">
          Connect your Freighter wallet to deposit or withdraw from tranches.
        </div>
      )}
      <div className="grid gap-6 md:grid-cols-3">
        {tranches.map((tranche) => {
          const Icon = tranche.icon
          return (
            <Card
              key={tranche.id}
              className={`${tranche.bgColor} ${tranche.borderColor} border backdrop-blur`}
            >
              <CardHeader>
                <div className="flex items-center justify-between">
                  <div className="flex items-center space-x-2">
                    <div className={`p-2 rounded-lg ${tranche.bgColor}`}>
                      <Icon className={`h-5 w-5 ${tranche.color}`} />
                    </div>
                    <CardTitle className="text-white">{tranche.name}</CardTitle>
                  </div>
                  <Badge variant="outline" className={`${tranche.color} border-0 bg-opacity-20`}>
                    {tranche.riskLevel}
                  </Badge>
                </div>
                <CardDescription className="text-slate-400">Risk-adjusted yield optimization</CardDescription>
              </CardHeader>
              <CardContent className="space-y-4">
                <div className="flex items-baseline justify-between">
                  <span className="text-sm text-slate-400">Current APY</span>
                  <span className="text-2xl font-bold text-white">{tranche.apy}%</span>
                </div>

                <div className="space-y-2">
                  <div className="flex justify-between text-sm">
                    <span className="text-slate-400">Total Deposited</span>
                    <span className="text-white">${(tranche.totalDeposited / 1_000_000).toFixed(1)}M</span>
                  </div>
                  <div className="flex justify-between text-sm">
                    <span className="text-slate-400">Collateral Ratio</span>
                    <span className="text-white">{tranche.collateralRatio}%</span>
                  </div>
                  <div className="flex justify-between text-sm">
                    <span className="text-slate-400">Min Deposit</span>
                    <span className="text-white">${tranche.minDeposit.toLocaleString()}</span>
                  </div>
                </div>

                <div className="pt-4 space-y-2">
                  <Button
                    className="w-full bg-gradient-to-r from-blue-500 to-purple-600 hover:from-blue-600 hover:to-purple-700"
                    disabled={!walletAddress}
                  >
                    Deposit
                  </Button>
                  <Button
                    variant="outline"
                    className="w-full border-slate-700 text-white hover:bg-slate-800"
                    disabled={!walletAddress}
                  >
                    Withdraw
                  </Button>
                </div>
              </CardContent>
            </Card>
          )
        })}
      </div>
    </div>
  )
}
