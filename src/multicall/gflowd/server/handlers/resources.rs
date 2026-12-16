use super::super::state::ServerState;
use axum::{extract::State, Json};
use serde_json::{json, Value};
use std::time::{Duration, SystemTime};

fn cpu_ticks(stat: &str) -> Option<(u64, u64, usize)> {
    let mut line = stat.lines().next()?.split_whitespace();
    if line.next()? != "cpu" {
        return None;
    }
    // Guest ticks are already included in user/nice. Exclude iowait from busy.
    let fields: Vec<u64> = line
        .take(8)
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    if fields.len() != 8 {
        return None;
    }
    let total = fields.iter().copied().try_fold(0u64, u64::checked_add)?;
    let count = stat
        .lines()
        .filter(|l| {
            l.strip_prefix("cpu")
                .is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()))
        })
        .count();
    Some((total, total - fields[3] - fields[4], count))
}

fn utilization(a: (u64, u64, usize), b: (u64, u64, usize)) -> Option<f64> {
    let total = b.0.checked_sub(a.0)?;
    let busy = b.1.checked_sub(a.1)?;
    if a.2 != b.2 || total == 0 || busy > total {
        return None;
    }
    Some(100.0 * busy as f64 / total as f64)
}

fn ram(mem: &str) -> Option<(u64, u64)> {
    let kb = |key: &str| {
        mem.lines()
            .find_map(|l| l.strip_prefix(key))?
            .split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()
    };
    let total = kb("MemTotal:")?;
    let used = total.checked_sub(kb("MemAvailable:")?)?;
    (total > 0).then_some((used, total))
}

async fn ticks() -> Option<(u64, u64, usize)> {
    cpu_ticks(&tokio::fs::read_to_string("/proc/stat").await.ok()?)
}

pub(in crate::multicall::gflowd::server) async fn read(
    State(server): State<ServerState>,
) -> Json<Value> {
    // Never hold the scheduler lock while sampling host utilization.
    let first = ticks().await;
    if first.is_some() {
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    let second = ticks().await;
    let pct = first.zip(second).and_then(|(a, b)| utilization(a, b));
    let memory = tokio::fs::read_to_string("/proc/meminfo")
        .await
        .ok()
        .and_then(|s| ram(&s));
    let state = server.scheduler.read().await;
    let (budget, reserved) = state.cpu_allocation();
    let now = SystemTime::now();
    let queue: Vec<_> = state.queue_order().into_iter().filter_map(|id| {
        let i = id.checked_sub(1)? as usize;
        let rt = state.job_runtimes().get(i)?;
        let spec = state.job_specs().get(i)?;
        Some(json!({
            "id": id, "name": spec.run_name, "user": spec.submitted_by,
            "priority": rt.priority, "cpus": rt.cpus, "gpus": rt.gpus,
            "ram_mb": rt.memory_limit_mb, "vram_mb": rt.gpu_memory_limit_mb,
            "reason": rt.reason, "dependencies": spec.depends_on_ids, "dependency": spec.depends_on,
            "wait_secs": spec.submitted_at.and_then(|t| now.duration_since(t).ok()).map(|d| d.as_secs())
        }))
    }).collect();
    drop(state);
    Json(json!({"cpu_pct":pct, "logical_cpus":second.map(|v|v.2),
        "ram_used_kib":memory.map(|v|v.0), "ram_total_kib":memory.map(|v|v.1),
        "budget":budget, "reserved":reserved, "queue":queue}))
}

#[test]
fn cpu_and_memory_samples() {
    let a = cpu_ticks("cpu 10 0 0 90 0 0 0 0 8 0\ncpu0 1\ncpu1 1").unwrap();
    let b = cpu_ticks("cpu 25 0 5 160 10 0 0 0 20 0\ncpu0 1\ncpu1 1").unwrap();
    assert_eq!(b.2, 2);
    assert_eq!(utilization(a, b), Some(20.0));
    assert_eq!(utilization(b, b), None);
    assert_eq!(utilization(b, a), None);
    assert_eq!(
        ram("MemTotal: 100 kB\nMemAvailable: 40 kB"),
        Some((60, 100))
    );
    assert_eq!(ram("MemTotal: 100 kB"), None);
}
