"use client"

import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, Legend, ResponsiveContainer } from "recharts"

const data = [
  { time: "00:00", senior: 4.2, mezzanine: 6.8, junior: 9.5 },
  { time: "04:00", senior: 4.3, mezzanine: 7.1, junior: 10.2 },
  { time: "08:00", senior: 4.1, mezzanine: 6.9, junior: 9.8 },
  { time: "12:00", senior: 4.4, mezzanine: 7.3, junior: 10.5 },
  { time: "16:00", senior: 4.5, mezzanine: 7.5, junior: 10.8 },
  { time: "20:00", senior: 4.3, mezzanine: 7.2, junior: 10.3 },
  { time: "24:00", senior: 4.6, mezzanine: 7.8, junior: 11.2 },
]

export function YieldChart() {
  return (
    <ResponsiveContainer width="100%" height={300}>
      <LineChart data={data}>
        <CartesianGrid strokeDasharray="3 3" stroke="#334155" />
        <XAxis dataKey="time" stroke="#94a3b8" />
        <YAxis stroke="#94a3b8" />
        <Tooltip
          contentStyle={{
            backgroundColor: "#0f172a",
            border: "1px solid #334155",
            borderRadius: "8px",
          }}
        />
        <Legend />
        <Line type="monotone" dataKey="senior" stroke="#3b82f6" strokeWidth={2} name="Senior APY %" />
        <Line type="monotone" dataKey="mezzanine" stroke="#8b5cf6" strokeWidth={2} name="Mezzanine APY %" />
        <Line type="monotone" dataKey="junior" stroke="#f59e0b" strokeWidth={2} name="Junior APY %" />
      </LineChart>
    </ResponsiveContainer>
  )
}
