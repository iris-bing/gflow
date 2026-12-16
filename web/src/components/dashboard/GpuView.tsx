import { useEffect, useState } from "react"
import { fetchJson, type GpuInfo, type IgnoredGpuProcess } from "@/api"
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { EmptyRow } from "@/components/dashboard/StatePanels"
import { StatusBadge } from "@/components/dashboard/StatusBadge"
import { SummaryPill } from "@/components/dashboard/SummaryPill"
import { cn } from "@/lib/utils"

type GpuStatus = "Available" | "Busy" | "Blocked"

const statusTone: Record<GpuStatus, string> = {
  Available:
    "border-emerald-200 bg-emerald-50/80 dark:border-emerald-900 dark:bg-emerald-950/25",
  Busy: "border-rose-200 bg-rose-50/80 dark:border-rose-900 dark:bg-rose-950/25",
  Blocked: "border-dashed bg-muted/40 opacity-60 grayscale dark:bg-muted/20",
}

const statusDot: Record<GpuStatus, string> = {
  Available: "bg-emerald-500",
  Busy: "bg-rose-500",
  Blocked: "bg-zinc-400 dark:bg-zinc-500",
}

/** Raw daemon reasons can be terse; surface the human-relevant parts. */
function formatGpuReason(reason: string | null | undefined): string | null {
  if (!reason) return null
  const manualIgnore = reason.match(/^manual_ignore\(gpu=\d+,pid=([\d,]+)\)$/)
  if (manualIgnore) return `Manually ignored (pids ${manualIgnore[1]})`
  return reason
}

type ProcessOwner = {
  pid: number
  username: string | null
  memory_used_bytes: number | null
}
type Usage = {
  owners: ProcessOwner[]
  utilization_pct: number | null
  memory_used_bytes: number | null
  memory_total_bytes: number | null
}
type GpuUsage = Record<string, Usage>

// A change of user need not trigger an availability event.
function useGpuUsage() {
  const [usage, setUsage] = useState<GpuUsage>({})
  useEffect(() => {
    let active = true
    let timer: number
    async function refresh() {
      const snapshot = await fetchJson<GpuUsage>("/gpu-processes/usage").catch(() => ({}))
      if (!active) return
      setUsage(snapshot)
      timer = window.setTimeout(refresh, 5000)
    }
    void refresh()
    return () => {
      active = false
      window.clearTimeout(timer)
    }
  }, [])
  return usage
}

export function GpuView({
  gpus,
  allowed,
  strategy,
  ignoredProcesses,
}: {
  gpus: GpuInfo[]
  allowed?: number[] | null
  strategy?: string
  ignoredProcesses: IgnoredGpuProcess[]
}) {
  const usage = useGpuUsage()
  const allowedSet = allowed?.length ? new Set(allowed) : null
  const availableCount = gpus.filter((gpu) => gpu.available).length
  const blockedCount = allowedSet
    ? gpus.filter((gpu) => !allowedSet.has(gpu.index)).length
    : 0

  return (
    <div className="grid gap-4 lg:grid-cols-[1fr_380px]">
      <Card className="rounded-lg">
        <CardHeader className="gap-3 border-b">
          <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
            <div>
              <CardTitle>GPU Slots</CardTitle>
              <CardDescription>
                {strategy ?? "default"} allocation ·{" "}
                {allowed?.length ? `allowed ${allowed.join(", ")}` : "all allowed"}
              </CardDescription>
            </div>
            <div className="flex flex-wrap gap-2">
              <SummaryPill label="Available" value={availableCount} tone="emerald" />
              <SummaryPill label="Busy" value={gpus.length - availableCount} tone="rose" />
              {blockedCount > 0 ? (
                <SummaryPill label="Blocked" value={blockedCount} tone="zinc" />
              ) : null}
            </div>
          </div>
        </CardHeader>
        <CardContent>
          {gpus.length ? (
            <GpuCardGrid gpus={gpus} allowed={allowed} usage={usage} />
          ) : (
            <div className="rounded-lg border p-4 text-sm text-muted-foreground">
              No GPU slots reported
            </div>
          )}
        </CardContent>
      </Card>

      <Card className="rounded-lg">
        <CardHeader className="border-b">
          <CardTitle>Ignored Processes</CardTitle>
          <CardDescription>{ignoredProcesses.length} configured</CardDescription>
        </CardHeader>
        <CardContent>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>GPU</TableHead>
                <TableHead>PID</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {ignoredProcesses.length ? (
                ignoredProcesses.map((process) => (
                  <TableRow key={`${process.gpu_index}-${process.pid}`}>
                    <TableCell>{process.gpu_index}</TableCell>
                    <TableCell className="font-mono text-xs">{process.pid}</TableCell>
                  </TableRow>
                ))
              ) : (
                <EmptyRow columns={2} label="No ignored GPU processes" />
              )}
            </TableBody>
          </Table>
        </CardContent>
      </Card>
    </div>
  )
}

function GpuCardGrid({
  usage,
  gpus,
  allowed,
}: {
  usage: GpuUsage
  gpus: GpuInfo[]
  allowed?: number[] | null
}) {
  const orderedGpus = [...gpus].sort((left, right) => left.index - right.index)
  const allowedSet = allowed?.length ? new Set(allowed) : null

  return (
    <div className="grid gap-3 sm:grid-cols-2 2xl:grid-cols-3">
      {orderedGpus.map((gpu) => (
        <GpuCard
          key={gpu.uuid}
          gpu={gpu}
          usage={usage[gpu.uuid]}
          blocked={allowedSet ? !allowedSet.has(gpu.index) : false}
        />
      ))}
    </div>
  )
}

function Meter({ label, value, percent, color }: {
  label: string
  value: string
  percent: number | null
  color: string
}) {
  return (
    <div>
      <div className="mb-1 flex flex-wrap justify-between gap-x-2 text-xs">
        <span className="text-muted-foreground">{label}</span>
        <span className="font-medium tabular-nums text-foreground">{value}</span>
      </div>
      <div aria-hidden="true" className="h-1.5 overflow-hidden rounded-full bg-foreground/10">
        {percent != null && (
          <div className={cn("h-full rounded-full", color)} style={{ width: percent + "%" }} />
        )}
      </div>
    </div>
  )
}

function GpuMetrics({ usage }: { usage?: Usage }) {
  const utilization = usage?.utilization_pct ?? null
  const used = usage?.memory_used_bytes
  const total = usage?.memory_total_bytes
  const gib = (bytes: number) => (bytes / 2 ** 30).toFixed(1)
  const memory = used != null && total != null && total > 0
    ? { percent: used / total * 100, text: `${gib(used)} / ${gib(total)} GiB` }
    : null

  return (
    <div className="my-3 space-y-2.5">
      <Meter label="GPU utilization" color="bg-sky-500" percent={utilization}
        value={utilization == null ? "N/A" : utilization + "%"} />
      <Meter label="VRAM" color="bg-violet-500" percent={memory?.percent ?? null}
        value={memory ? `${memory.text} · ${Math.round(memory.percent)}%` : "N/A"} />
    </div>
  )
}

function formatProcessMemory(bytes: number | null) {
  if (bytes == null) return "N/A"
  if (bytes < 2 ** 30) return Math.round(bytes / 2 ** 20) + " MiB"
  return (bytes / 2 ** 30).toFixed(2) + " GiB"
}

function GpuCard({ gpu, blocked, usage }: {
  gpu: GpuInfo
  blocked: boolean
  usage?: Usage
}) {
  const processes = usage?.owners ?? []
  const status: GpuStatus = blocked ? "Blocked" : gpu.available ? "Available" : "Busy"
  const reason = formatGpuReason(gpu.reason)
  const external = reason?.match(/^unmanaged\(pid=([\d,]+)\)$/)
  const fallback = blocked ? "Outside allowed set" : gpu.available && !processes.length ? "Idle" : "In use"
  const detail = external && processes.length ? "External" : reason ?? fallback

  return (
    <div className={cn("rounded-lg border p-3", statusTone[status])}>
      <div className="flex items-center justify-between gap-2">
        <span className="flex items-center gap-2 font-mono text-sm font-semibold">
          <span className={cn("size-2 shrink-0 rounded-full", statusDot[status])} />
          GPU {gpu.index}
        </span>
        <StatusBadge value={status} />
      </div>
      <GpuMetrics usage={usage} />
      <div className="flex flex-wrap justify-between gap-1 border-t pt-2 text-xs text-muted-foreground">
        <span className="break-all">{detail}</span>
        {processes.length > 0 && (
          <span>{processes.length} {processes.length === 1 ? "process" : "processes"}</span>
        )}
      </div>
      {processes.length > 0 && (
        <div className="my-1 max-h-44 overflow-auto">
          <table className="w-full text-left text-xs tabular-nums" aria-label={`GPU ${gpu.index} compute processes`}>
            <thead className="text-muted-foreground">
              <tr>
                <th className="py-1 font-medium">User</th>
                <th className="px-2 font-medium">PID</th>
                <th className="text-right font-medium">VRAM</th>
              </tr>
            </thead>
            <tbody>
              {processes.map(({ pid, username, memory_used_bytes }) => (
                <tr key={pid} className="text-foreground">
                  <td className="break-all py-1 font-mono font-semibold">{username ?? "Unknown user"}</td>
                  <td className="px-2 font-mono">{pid}</td>
                  <td className="whitespace-nowrap text-right">{formatProcessMemory(memory_used_bytes)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
      <div
        className="mt-1 truncate font-mono text-[11px] text-muted-foreground/70"
        title={gpu.uuid}
      >
        {gpu.uuid}
      </div>
    </div>
  )
}