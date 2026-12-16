import { useEffect, useState } from "react"
import { fetchJson } from "@/api"
import { formatSeconds } from "@/lib/format"
import { cn } from "@/lib/utils"

type QueueItem = {
  id: number
  name: string | null
  user: string
  priority: number
  cpus: number
  gpus: number
  ram_mb: number | null
  vram_mb: number | null
  reason: string | null
  dependencies: number[]
  dependency: number | null
  wait_secs: number | null
}

type Resources = {
  cpu_pct: number | null
  logical_cpus: number | null
  ram_used_kib: number | null
  ram_total_kib: number | null
  budget: number | null
  reserved: number
  queue: QueueItem[]
}

export function useResources(refreshKey: number) {
  const [data, setData] = useState<Resources | null>()
  useEffect(() => {
    let active = true
    let timer: number
    async function poll() {
      const result = await fetchJson<Resources>("/resources").catch(() => null)
      if (!active) return
      setData(result)
      timer = window.setTimeout(poll, 5000)
    }
    void poll()
    return () => {
      active = false
      window.clearTimeout(timer)
    }
  }, [refreshKey])
  return data
}

type Props = { data: Resources | null | undefined }

function Metric({ title, value, detail, percent, color }: {
  title: string; value: string; detail: string; percent: number | null; color: string
}) {
  return (
    <div className="min-w-0 rounded-lg border bg-card p-4 shadow-xs">
      <div className="flex items-center justify-between gap-2 text-sm font-medium">
        {title}<span className="font-mono text-lg">{value}</span>
      </div>
      <div className="my-2 h-1.5 overflow-hidden rounded-full bg-muted">
        {percent != null && <div className={cn("h-full rounded-full", color)} style={{ width: Math.min(percent, 100) + "%" }} />}
      </div>
      <div className="text-xs text-muted-foreground">{detail}</div>
    </div>
  )
}

export function HostMetrics({ data }: Props) {
  const cpu = data?.cpu_pct ?? null
  const used = data?.ram_used_kib
  const total = data?.ram_total_kib
  const ram = used != null && total ? 100 * used / total : null
  const pct = (v: number | null) => v == null ? "N/A" : v.toFixed(1) + "%"
  return (
    <div className="grid gap-3 sm:grid-cols-3">
      <Metric title="Host CPU" value={pct(cpu)} percent={cpu} color="bg-sky-500"
        detail={data?.logical_cpus ? data.logical_cpus + " logical CPUs" : "Host sample unavailable"} />
      <Metric title="Host RAM" value={pct(ram)} percent={ram} color="bg-violet-500"
        detail={used != null && total ? `${(used / 2**20).toFixed(1)} / ${(total / 2**20).toFixed(1)} GiB` : "Host sample unavailable"} />
      <Metric title="CPU requests" value={data ? `${data.reserved} / ${data.budget ?? "—"}` : "N/A"}
        percent={data?.budget ? data.reserved * 100 / data.budget : null} color="bg-emerald-500"
        detail={!data ? "Budget unavailable" : data.budget ? "Running jobs / scheduling budget" : "Running jobs · No budget configured"} />
    </div>
  )
}

const reasons: Record<string, string> = {
  WaitingForCpu: "CPU budget", WaitingForMemory: "Host RAM", WaitingForGpu: "GPU",
  WaitingForStartTime: "Start time", WaitingForQuota: "Quota",
  WaitingForResources: "Resources", WaitingForDependency: "Dependency",
}

function memory(mb: number | null) {
  if (mb == null) return "—"
  return mb < 1024 ? mb + " MiB" : Number((mb / 1024).toFixed(2)) + " GiB"
}

export function QueueView({ data }: Props) {
  const queue = data?.queue ?? []
  return (
    <section className="min-w-0 rounded-lg border bg-card p-4 shadow-xs">
      <h2 className="font-semibold">Queue{data && ` · ${queue.length}`}</h2>
      <p className="mb-4 text-xs text-muted-foreground">
        Scheduler review order · Jobs that fit can start sooner. VRAM is per GPU.
      </p>
      {!data || !queue.length ? (
        <p className="py-6 text-center text-sm text-muted-foreground">
          {data === undefined ? "Loading queue…" : data === null ? "Queue unavailable" : "No jobs waiting"}
        </p>
      ) : (
        <div className="overflow-x-auto">
          <table className="w-full whitespace-nowrap text-left text-sm tabular-nums">
            <thead className="bg-muted/60 text-xs text-muted-foreground">
              <tr>{["Order","Job","User","Priority","Waiting","Reason","Depends on","CPUs","GPUs","RAM","VRAM"].map(h =>
                <th key={h} className="px-2 py-3 font-medium">{h}</th>)}</tr>
            </thead>
            <tbody>
              {queue.map((job, i) => {
                const deps = job.dependencies.length ? job.dependencies : job.dependency ? [job.dependency] : []
                return (
                  <tr key={job.id} className="border-b last:border-0 [&>td]:px-2 [&>td]:py-3">
                    <td>{i+1}</td>
                    <td className="font-medium">#{job.id} {job.name}</td>
                    <td>{job.user}</td>
                    <td>{job.priority}</td>
                    <td>{job.wait_secs == null ? "—" : formatSeconds(job.wait_secs)}</td>
                    <td><span className="rounded bg-sky-500/10 px-2 py-1 text-xs text-sky-700 dark:text-sky-300">
                      {job.reason ? reasons[job.reason] ?? "Resources" : "Scheduling"}
                    </span></td>
                    <td>{deps.map(id => "#" + id).join(", ") || "—"}</td>
                    <td>{job.cpus}</td><td>{job.gpus || "CPU only"}</td>
                    <td>{memory(job.ram_mb)}</td><td>{memory(job.vram_mb)}</td>
                  </tr>
                )
              })}
            </tbody>
          </table>
        </div>
      )}
    </section>
  )
}
