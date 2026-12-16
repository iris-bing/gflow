use super::super::state::ServerState;
use axum::{extract::State, Json};
use std::{
    collections::{BTreeSet, HashMap},
    time::Duration,
};

#[derive(serde::Serialize)]
pub(in crate::multicall::gflowd::server) struct Owner {
    pid: u32,
    username: Option<String>,
    memory_used_bytes: Option<u64>,
}

#[derive(Default, serde::Serialize)]
pub(in crate::multicall::gflowd::server) struct Usage {
    owners: Vec<Owner>,
    utilization_pct: Option<u32>,
    memory_used_bytes: Option<u64>,
    memory_total_bytes: Option<u64>,
}

impl Usage {
    fn set_metrics(&mut self, utilization: Option<u32>, memory: Option<(u64, u64)>) {
        self.utilization_pct = utilization.filter(|v| *v <= 100);
        let valid = memory.filter(|(used, total)| *total > 0 && used <= total);
        (self.memory_used_bytes, self.memory_total_bytes) = valid.unzip();
    }
}

// Query only dashboard GPUs, outside the scheduler lock and scheduling path.
fn sample(uuids: Vec<String>) -> HashMap<String, Usage> {
    let mut samples = HashMap::new();
    if uuids.is_empty() {
        return samples;
    }
    let Ok(nvml) = nvml_wrapper::Nvml::init() else {
        return samples;
    };
    for uuid in uuids {
        let Ok(device) = nvml.device_by_uuid(uuid.as_str()) else {
            continue;
        };
        let mut usage = Usage::default();
        usage.set_metrics(
            device.utilization_rates().ok().map(|rates| rates.gpu),
            device.memory_info().ok().map(|m| (m.used, m.total)),
        );
        samples.insert(uuid, usage);
    }
    samples
}

pub(in crate::multicall::gflowd::server) async fn gpu_usage(
    State(server): State<ServerState>,
) -> Json<HashMap<String, Usage>> {
    let (uuids, snapshot) = {
        let state = server.scheduler.read().await;
        let uuids = state.info().gpus.into_iter().map(|gpu| gpu.uuid).collect();
        (uuids, state.gpu_compute_processes.clone())
    };
    let pids = snapshot
        .values()
        .flat_map(|processes| processes.keys())
        .copied()
        .collect::<BTreeSet<_>>();
    let (samples, names) = tokio::join!(
        tokio::task::spawn_blocking(move || sample(uuids)),
        lookup(&pids)
    );
    let mut usage = samples.unwrap_or_default();
    for (uuid, processes) in snapshot {
        usage.entry(uuid).or_default().owners = processes
            .into_iter()
            .map(|(pid, memory_used_bytes)| Owner {
                memory_used_bytes,
                pid,
                username: names.get(&pid).cloned(),
            })
            .collect();
    }
    Json(usage)
}

#[test]
fn gpu_usage_distinguishes_idle_from_unavailable() {
    let mut usage = Usage::default();
    usage.set_metrics(Some(0), Some((0, 1024)));
    assert_eq!(usage.utilization_pct, Some(0));
    assert_eq!(usage.memory_used_bytes, Some(0));
    usage.set_metrics(None, Some((1024, 1024)));
    assert_eq!(usage.utilization_pct, None);
    assert_eq!(usage.memory_total_bytes, Some(1024));
    usage.set_metrics(Some(100), Some((1, 0)));
    assert_eq!(usage.utilization_pct, Some(100));
    assert_eq!(usage.memory_used_bytes, None);
    usage.set_metrics(Some(101), Some((1025, 1024)));
    assert_eq!(usage.utilization_pct, None);
    assert_eq!(usage.memory_total_bytes, None);
}

async fn lookup(pids: &BTreeSet<u32>) -> HashMap<u32, String> {
    if pids.is_empty() {
        return HashMap::new();
    }
    let ids = pids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let mut ps = tokio::process::Command::new("/usr/bin/ps");
    ps.kill_on_drop(true)
        .args(["-p", &ids, "-o", "pid=,user:128="]);
    let Ok(Ok(output)) = tokio::time::timeout(Duration::from_secs(2), ps.output()).await else {
        return HashMap::new();
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let (pid, user) = line.trim().split_once(char::is_whitespace)?;
            let pid = pid.parse().ok()?;
            let user = user.trim();
            (pids.contains(&pid) && !user.is_empty()).then(|| (pid, user.to_owned()))
        })
        .collect()
}

#[cfg(all(test, target_os = "linux"))]
#[tokio::test]
async fn gpu_owner_lookup_handles_exited_process() {
    let pid = std::process::id();
    let owners = lookup(&BTreeSet::from([pid, 9999999])).await;
    assert_eq!(owners.len(), 1);
    assert!(!owners[&pid].is_empty());
    assert!(lookup(&BTreeSet::new()).await.is_empty());
}
