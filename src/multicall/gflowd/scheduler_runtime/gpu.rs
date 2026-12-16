use super::*;

use nvml_wrapper::enums::device::UsedGpuMemory;

/// Compute PIDs with optional per-process VRAM in bytes, scoped to one GPU.
struct GpuProcessObservation {
    index: u32,
    uuid: GpuUuid,
    processes: Result<std::collections::BTreeMap<u32, Option<u64>>, String>,
}

struct GpuObservationSnapshot {
    observations: Vec<GpuProcessObservation>,
    inventory_complete: bool,
}

#[cfg(test)]
#[derive(Debug, Clone, Copy)]
pub(crate) enum GpuObservationFailure {
    DeviceCount,
    DeviceLookup,
    UuidLookup,
    ProcessQuery,
}

impl SchedulerRuntime {
    /// Snapshot the compute processes NVML reports on each managed GPU.
    ///
    /// Returns `None` only when NVML is unavailable. Incomplete NVML
    /// observations are returned explicitly so refresh can fail closed.
    fn observe_gpu_processes(&self) -> Option<GpuObservationSnapshot> {
        #[cfg(test)]
        if let Some(failure) = self.fake_gpu_observation_failure {
            return match failure {
                GpuObservationFailure::DeviceCount => Some(GpuObservationSnapshot {
                    observations: Vec::new(),
                    inventory_complete: false,
                }),
                GpuObservationFailure::DeviceLookup | GpuObservationFailure::UuidLookup => {
                    Some(GpuObservationSnapshot {
                        observations: Vec::new(),
                        inventory_complete: false,
                    })
                }
                GpuObservationFailure::ProcessQuery => Some(GpuObservationSnapshot {
                    observations: self
                        .scheduler
                        .gpu_slots
                        .iter()
                        .map(|(uuid, slot)| GpuProcessObservation {
                            index: slot.index,
                            uuid: uuid.clone(),
                            processes: if slot.index == 0 {
                                Err("injected process query failure".into())
                            } else {
                                Ok(Default::default())
                            },
                        })
                        .collect(),
                    inventory_complete: true,
                }),
            };
        }

        #[cfg(test)]
        if let Some(fake) = &self.fake_gpu_processes {
            return Some(GpuObservationSnapshot {
                observations: fake
                    .iter()
                    .map(|(uuid, pids)| GpuProcessObservation {
                        index: self
                            .scheduler
                            .gpu_slots
                            .get(uuid)
                            .map(|slot| slot.index)
                            .unwrap_or_default(),
                        uuid: uuid.clone(),
                        processes: Ok(pids.iter().map(|&pid| (pid, None)).collect()),
                    })
                    .collect(),
                inventory_complete: true,
            });
        }

        #[cfg(test)]
        if let Some(fake) = &self.fake_gpu_inventory {
            return Some(GpuObservationSnapshot {
                observations: fake
                    .iter()
                    .map(|(index, uuid, pids)| GpuProcessObservation {
                        index: *index,
                        uuid: uuid.clone(),
                        processes: Ok(pids.iter().map(|&pid| (pid, None)).collect()),
                    })
                    .collect(),
                inventory_complete: true,
            });
        }

        let nvml = self.nvml.as_ref()?;
        let Ok(device_count) = nvml.device_count() else {
            tracing::warn!("Failed to query NVML device count during GPU refresh");
            return Some(GpuObservationSnapshot {
                observations: Vec::new(),
                inventory_complete: false,
            });
        };

        let mut observations = Vec::new();
        let mut inventory_complete = true;
        for i in 0..device_count {
            let Ok(device) = nvml.device_by_index(i) else {
                tracing::warn!(gpu_index = i, "Failed to query NVML device by index");
                inventory_complete = false;
                continue;
            };
            let Ok(uuid) = device.uuid() else {
                tracing::warn!(gpu_index = i, "Failed to query NVML device UUID");
                inventory_complete = false;
                continue;
            };
            let processes = device
                .running_compute_processes()
                .map(|processes| {
                    processes
                        .into_iter()
                        .map(|proc| {
                            let bytes = match proc.used_gpu_memory {
                                UsedGpuMemory::Used(bytes) => Some(bytes),
                                UsedGpuMemory::Unavailable => None,
                            };
                            (proc.pid, bytes)
                        })
                        .collect()
                })
                .map_err(|error| format!("{error:?}"));
            observations.push(GpuProcessObservation {
                index: i,
                uuid,
                processes,
            });
        }
        Some(GpuObservationSnapshot {
            observations,
            inventory_complete,
        })
    }

    /// Recompute each slot's `available` flag from running jobs and the GPU
    /// processes NVML currently reports.
    ///
    /// `slot.available` is a cached value that the scheduler reads directly, so
    /// call this before every scheduling decision; otherwise a GPU freed since
    /// the last refresh still looks busy.
    pub(super) fn refresh_gpu_slots(&mut self) {
        self.gpu_compute_processes.clear();
        let Some(snapshot) = self.observe_gpu_processes() else {
            return;
        };
        // A missing identity invalidates the inventory. A failed process
        // query is local to its verified UUID and is handled per slot below.
        if !snapshot.inventory_complete {
            tracing::warn!("NVML GPU observation incomplete; blocking new GPU scheduling");
            for slot in self.scheduler.gpu_slots_mut().values_mut() {
                slot.available = false;
                slot.reason = Some("nvml_observation_incomplete".to_string());
            }
            return;
        }
        let observations = snapshot.observations;

        let managed_uuids: HashSet<_> = self.scheduler.gpu_slots.keys().cloned().collect();
        let mut observed_managed_uuids = HashSet::new();
        let identity_is_trustworthy = observations.iter().all(|observation| {
            let Some(slot) = self.scheduler.gpu_slots.get(&observation.uuid) else {
                return true;
            };
            slot.index == observation.index
                && observed_managed_uuids.insert(observation.uuid.clone())
        }) && observed_managed_uuids == managed_uuids;
        if !identity_is_trustworthy {
            tracing::warn!("NVML GPU observation does not match managed GPU identities; blocking new GPU scheduling");
            for slot in self.scheduler.gpu_slots_mut().values_mut() {
                slot.available = false;
                slot.reason = Some("nvml_gpu_identity_changed".to_string());
            }
            return;
        }

        let mut running_shared_gpu_indices = HashSet::new();
        let mut running_exclusive_gpu_indices = HashSet::new();

        for rt in self
            .scheduler
            .job_runtimes()
            .iter()
            .filter(|rt| rt.state == JobState::Running)
        {
            let Some(gpu_ids) = rt.gpu_ids.as_ref() else {
                continue;
            };

            match rt.gpu_sharing_mode {
                GpuSharingMode::Shared => {
                    for &gpu in gpu_ids {
                        running_shared_gpu_indices.insert(gpu);
                    }
                }
                GpuSharingMode::Exclusive => {
                    for &gpu in gpu_ids {
                        running_exclusive_gpu_indices.insert(gpu);
                    }
                }
            }
        }

        let ignored_snapshot = self.ignored_gpu_processes.clone();
        let mut active_ignored = ignored_snapshot.clone();
        for observation in observations {
            let GpuProcessObservation {
                uuid, processes, ..
            } = observation;
            let Some(slot) = self.scheduler.gpu_slots_mut().get_mut(&uuid) else {
                continue;
            };

            let occupied_by_exclusive = running_exclusive_gpu_indices.contains(&slot.index);
            let occupied_by_shared = running_shared_gpu_indices.contains(&slot.index);
            let slot_index = slot.index;

            match processes {
                Ok(processes) => {
                    let mut unmanaged_pids: Vec<_> = processes.keys().copied().collect();
                    // Include managed and ignored processes in the read-only dashboard snapshot.
                    self.gpu_compute_processes.insert(uuid, processes);

                    let ignored_pids: Vec<u32> = unmanaged_pids
                        .iter()
                        .copied()
                        .filter(|pid| {
                            ignored_snapshot.contains(&IgnoredGpuProcess {
                                gpu_index: slot_index,
                                pid: *pid,
                            })
                        })
                        .collect();

                    active_ignored.retain(|entry| entry.gpu_index != slot_index);
                    for pid in &ignored_pids {
                        active_ignored.insert(IgnoredGpuProcess {
                            gpu_index: slot_index,
                            pid: *pid,
                        });
                    }

                    unmanaged_pids.retain(|pid| {
                        !ignored_snapshot.contains(&IgnoredGpuProcess {
                            gpu_index: slot_index,
                            pid: *pid,
                        })
                    });
                    let is_free_in_nvml = unmanaged_pids.is_empty();
                    slot.available = if occupied_by_exclusive {
                        false
                    } else if occupied_by_shared {
                        true
                    } else {
                        is_free_in_nvml
                    };

                    if !occupied_by_exclusive && !occupied_by_shared {
                        if !is_free_in_nvml {
                            slot.reason = Some(format_unmanaged_process_reason(&unmanaged_pids));
                        } else if !ignored_pids.is_empty() {
                            slot.reason =
                                Some(format_manual_ignore_reason(slot_index, &ignored_pids));
                        } else {
                            slot.reason = None;
                        }
                    } else {
                        slot.reason = None;
                    }
                }
                Err(error) => {
                    tracing::warn!(
                        gpu_index = slot_index,
                        error = %error,
                        "Failed to inspect running GPU processes; keeping scheduler conservative"
                    );
                    slot.available = false;
                    slot.reason = Some("nvml_query_failed".to_string());
                }
            }
        }
        self.ignored_gpu_processes = active_ignored;
    }

    fn current_compute_processes_on_gpu(&self, gpu_index: u32) -> Result<Vec<u32>> {
        let nvml = self
            .nvml
            .as_ref()
            .context("NVML is unavailable; GPU process inspection is not supported")?;

        if !self.scheduler.has_gpu_index(gpu_index) {
            anyhow::bail!(
                "Invalid GPU index {} (scheduler does not manage that GPU)",
                gpu_index,
            );
        }

        let device = nvml
            .device_by_index(gpu_index)
            .with_context(|| format!("Failed to inspect GPU {}", gpu_index))?;
        let mut pids = device
            .running_compute_processes()
            .with_context(|| format!("Failed to inspect running processes on GPU {}", gpu_index))?
            .into_iter()
            .map(|proc| proc.pid)
            .collect::<Vec<_>>();
        pids.sort_unstable();
        pids.dedup();
        Ok(pids)
    }

    pub fn ignore_gpu_process(&mut self, gpu_index: u32, pid: u32) -> Result<bool> {
        let current_pids = self.current_compute_processes_on_gpu(gpu_index)?;
        if !current_pids.contains(&pid) {
            anyhow::bail!("PID {} is not currently running on GPU {}", pid, gpu_index);
        }

        let inserted = self
            .ignored_gpu_processes
            .insert(IgnoredGpuProcess { gpu_index, pid });
        self.refresh_gpu_slots();
        Ok(inserted)
    }

    pub fn unignore_gpu_process(&mut self, gpu_index: u32, pid: u32) -> bool {
        let removed = self
            .ignored_gpu_processes
            .remove(&IgnoredGpuProcess { gpu_index, pid });
        self.refresh_gpu_slots();
        removed
    }

    pub fn list_ignored_gpu_processes(&self) -> Vec<IgnoredGpuProcess> {
        let mut processes = self
            .ignored_gpu_processes
            .iter()
            .cloned()
            .collect::<Vec<_>>();
        processes.sort_unstable();
        processes
    }
}

fn format_pid_list(pids: &[u32]) -> String {
    pids.iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

pub(super) fn format_manual_ignore_reason(gpu_index: u32, ignored_pids: &[u32]) -> String {
    format!(
        "manual_ignore(gpu={},pid={})",
        gpu_index,
        format_pid_list(ignored_pids)
    )
}

pub(super) fn format_unmanaged_process_reason(unmanaged_pids: &[u32]) -> String {
    format!("unmanaged(pid={})", format_pid_list(unmanaged_pids))
}
