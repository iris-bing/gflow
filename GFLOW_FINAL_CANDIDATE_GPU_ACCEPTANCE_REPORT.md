# gflow Final Candidate GPU Acceptance Report

Date: 2026-12-11
Candidate: `90e7e229daf58d8b63ae8e6f6057772fb1a1af57`
Branch: `fix/r01-job-lifecycle-reconciliation`

## Decision

**FINAL GPU ACCEPTANCE — PASS**

The candidate passed the authorized local RTX 3060 regression within the 3
GPU-minute budget. No unsafe allocation, duplicate execution, conflicting
daemon, or GPU leak was observed. The supported recommendation is:

**GO FOR SUPERVISED RESEARCH USE**

This is not authorization to merge, release, deploy a formal service, use the
remote GPU, or start unattended research. The prior CPU review remains the
boundary for unattended use.

## Preflight

- Local checkout was on the authorized branch and candidate HEAD.
- Local, remote, and PR HEADs were verified as the candidate SHA before testing.
- The test binary was the candidate checkout's `target/debug/gflow`.
- The local device was the authorized single RTX 3060 (device index 0); its
  UUID was verified during preflight and is intentionally redacted here.
- NVML discovery succeeded. The preflight showed graphics-only occupancy and
  no compute application owned by another workload; no unrelated process was
  terminated.
- Tests used private ports 45991/45992 and independent XDG state directories.
- The existing unrelated gflow instance was not modified.

## Acceptance Matrix

| Test | Result | Evidence |
|---|---|---|
| Candidate SHA verification | PASS | Local/remote/PR all at candidate SHA before test |
| Real NVML discovery | PASS | RTX 3060 discovered through the runtime monitor |
| UUID / index mapping | PASS | Managed device index 0 matched the preflight identity observation |
| CUDA smoke | PASS | Job 1, `CUDA_SMOKE NVIDIA GeForce RTX 3060 2048`, exit 0, Finished |
| Exclusive allocation | PASS | Jobs 2 and 3 each received one GPU; no simultaneous exclusive allocation |
| Queue progression | PASS | Job 2 Running while Job 3 Pending; Job 3 started after Job 2 released |
| External occupancy protection | PASS | Job 5 waited 25 seconds while owned external CUDA PID was visible in NVML |
| Automatic scheduling recovery | PASS | Job 6 ran automatically after external process exit; no resubmission |
| Daemon crash recovery | PASS | Job 7 survived daemon-child SIGKILL and was reconciled by replacement |
| Offline completion | PASS | Job 7 payload completed during the daemon-offline window; same ID Finished |
| Supervisor crash recovery | PASS | Job 8 survived supervisor SIGKILL; systemd replacement had `NRestarts=1` |
| Instance adoption | PASS | Existing daemon remained and replacement supervisor adopted the instance |
| No duplicate daemon | PASS | Supervisor/lock path rejected conflicting ownership; one daemon remained |
| No duplicate execution | PASS | Jobs 1–3, 6–8 each emitted one completion; no retry/resubmission |
| Explicit stop | PASS | Temporary D/E instances were explicitly stopped after testing |
| GPU cleanup | PASS | No test compute process remained; temporary units and runners exited |
| GPU budget compliance | PASS | Conservative total about 128 seconds (2.14 GPU-minutes) |

## Job Evidence

### Test A — Real CUDA Smoke

Job 1 (`gjob-1-final-gpu-smoke`) requested one exclusive GPU, was allocated
device 0, performed a real PyTorch CUDA matrix multiplication, printed the
RTX 3060 name and result `2048`, and reached Finished with exit code 0. The
observed scheduler-held runtime was 21 seconds.

### Test B — Queue and Exclusive Allocation

Jobs 2 and 3 (`gjob-2-final-queue-a`, `gjob-3-final-queue-b`) both requested one
exclusive GPU. The queue showed Job 2 Running and Job 3 Pending. The daemon log
records Job 2 finishing before Job 3 transitioned to Running. Both logs contain
one CUDA result (`QUEUE_A 1024`, `QUEUE_B 1024`) and both resources were
released.

### Test C — External Occupancy Protection

An owned, unmanaged CUDA process was started outside gflow and its PID was
confirmed in the NVML compute-app query. Job 5 was submitted during that
25-second occupancy window and remained pending with a 25-second wait. The
external process exited naturally. Job 5 then started, but its first submission
used an invalid single-string command wrapper and failed with “No such file or
directory”; it did not execute CUDA. This is recorded as a harness submission
failure, not hidden.

Job 6 was then submitted with the correct argument form after external exit.
It ran real CUDA, printed `GUARDED_CUDA 1024`, and Finished with exit code 0.
No manual resubmission was required to recover the protected queue; the second
submission was only a corrected harness invocation after the first malformed
invocation.

### Test D — Daemon Crash and Offline Completion

Job 7 (`gjob-7-final-daemon-crash`) was Running when only the owned direct
daemon child was sent SIGKILL. The supervisor and durable runner remained
alive. The payload printed both `CRASH_PAYLOAD_START` and
`CRASH_PAYLOAD_DONE` while the daemon was offline. After the configured
replacement delay, the replacement daemon reconciled Job 7 as Finished; the
Job ID and completion were preserved and no second execution occurred.

### Test E — Supervisor Crash and Adoption

Job 8 (`gjob-8-final-supervisor-crash`) ran under a temporary user-level
systemd unit with `KillMode=process`. Only the supervisor PID was sent SIGKILL.
systemd recorded the failure and started the replacement with `NRestarts=1`;
the daemon and runner were left alive. Job 8 emitted one start and one done
marker and reached Finished under the same Job ID. The temporary unit was
stopped and unloaded after verification.

## Resource Accounting and Cleanup

The conservative accounting used scheduler-held job runtimes of 21, 14, 9, 8,
4, 12, 15, and 20 seconds for Jobs 1–8, plus 25 seconds for the unmanaged
external CUDA process. The total is approximately 128 seconds, or 2.14
GPU-minutes, below the authorized 3 GPU-minutes. This is a wall-time budget
estimate and intentionally rounds up rather than claiming kernel-only time.

Final checks found no test CUDA compute application, no test payload/runner,
no temporary supervisor, and no loaded temporary systemd unit. The existing
desktop graphics processes and unrelated gflow instance were not touched.
Private B1/B2 reports remain untracked and were not modified or uploaded.

## Remaining Boundaries

- This is supervised local-GPU acceptance only.
- No remote GPU acceptance was performed in this task.
- No formal service was installed or changed.
- The prior CPU independent review recorded a historical timing-test failure
  followed by a passing targeted rerun; that remains part of the documented
  CPU evidence.
- GPU acceptance does not establish unattended research readiness, merge
  approval, release readiness, or Mojito integration readiness.
