# Stage B.3 — Offline Completion Recovery Verification

Date: 2026-12-11
Scope: local RTX 3060 only; process executor; isolated user-level test instances
Decision: **STAGE B.3 ACCEPTED — TEST DESIGN CORRECTED**

## Decision summary

Stage B.3 corrected the historical Job 15 experiment and verified the intended
failure boundary. A daemon-child crash, with `gflowd supervise` left alive and
configured for delayed replacement, preserves a running CUDA payload and
reconciles a durable terminal result without resubmission or duplicate GPU
allocation. The same behavior was verified for success, failure, and a queued
follow-on job.

This is an acceptance of the corrected offline-completion test design within
the local process-executor scope. It is not a claim about remote GPU recovery,
tmux execution, logout/boot persistence, or unattended research.

## Historical Job 15 adjudication

Job 15 from the Stage B.2 remote report is retained as historical evidence and
was not rewritten. It is classified as **Category A — invalid failure
injection**, not as a scheduler defect:

- The experiment stopped the whole transient service with `systemctl --user
  stop`.
- The stop removed the daemon/supervisor and also cleaned the runner/payload
  through the service lifecycle boundary.
- The payload stopped after partial progress; no completion marker, runner
  metadata, or durable result was present.
- The replacement daemon correctly observed an incomplete job and marked it
  Failed.

This was a service-stop/cancel-style teardown, not a daemon-only crash. It
cannot prove that gflow loses a completion that occurs while the daemon is
offline. The similarity to the earlier Stage A.1 symptom is noted, but the
immediate cause here was cgroup/service teardown, not a reproduced scheduler
bug. No source change was made for Job 15.

## Corrected experiment

The corrected injection was performed only after the job was durably Running:

1. Start an isolated `gflowd supervise` instance with a 15-second replacement
   delay and a bounded restart count.
2. Submit one CUDA job or a durable queued pair on GPU 0 of the local RTX 3060.
3. Kill only the daemon child with SIGKILL. Leave the supervisor and payload
   alive. Do not use `systemctl stop`, `gflowd stop`, cancellation, or payload
   termination as the crash injection.
4. Observe the offline window, then allow the supervisor to replace the daemon.
5. Verify the original Job ID, durable runner result, final state, exactly-once
   payload markers, queue progression, and GPU cleanup.

## Evidence timeline

All times below are local test timestamps. Process IDs, hostnames, UUIDs, and
private filesystem paths are intentionally omitted from this report.

### CPU-only regression evidence

- Job 1 failure path: daemon-only SIGKILL while the payload was Running; the
  payload reached its natural exit 7 and the replacement reconciled the same
  Job ID as Failed. Start and completion markers each occurred once.
- Job 2 success path: during the daemon-offline window the durable result was
  present with `exit_code: 0`; after delayed replacement the same Job ID was
  Finished, with one start and one completion marker.
- Existing targeted regressions independently passed for offline success,
  offline failure with `exit_code=7`, and pending queue recovery.

### GPU success path

- Job 1, local RTX 3060, actual CUDA Driver API payload.
- Daemon-only SIGKILL occurred at 02:50:50 local test time.
- During the offline window, the durable result was observed with
  `exit_code: 0` before daemon replacement.
- Replacement occurred after the configured delay; the original Job 1 became
  Finished.
- CUDA markers showed device discovery, four progress steps, synchronized
  memset, and one completion marker. No Compute process remained afterward.

### GPU failure path

- Job 1 in the corrected direct-failure run, local RTX 3060, actual CUDA
  Driver API payload configured to exit 7.
- Daemon-only SIGKILL occurred at 03:01:31 local test time.
- During the daemon-offline window the HTTP endpoint was unavailable, while
  the payload remained alive. At 03:01:39 the durable runner result was:
  `exit_code: 7`, `signal: null`.
- After delayed replacement, the original Job 1 was Failed. CUDA completion
  marker appeared exactly once and no Compute process remained.

### GPU queued-pair path

- A long-running CUDA Job 1 and a queued CUDA Job 2 were persisted before the
  daemon-only SIGKILL.
- After replacement, Job 1 Finished first and Job 2 started next and Finished.
- Each job emitted one completion marker; no duplicate execution or duplicate
  GPU allocation was observed.

## Test matrix

| Capability | Result | Evidence |
|---|---|---|
| Historical Job 15 interpretation | PASS | Invalid service-stop injection; historical evidence preserved |
| Correct daemon-only crash injection | PASS | Supervisor remained alive; only daemon child was SIGKILLed |
| CPU offline success, exit 0 | PASS | Durable result observed during downtime; original Job ID Finished |
| CPU offline failure, exit 7 | PASS | Targeted E2E and new recovery run; original Job ID Failed |
| GPU offline success, exit 0 | PASS | Real CUDA result observed during downtime; original Job ID Finished |
| GPU offline failure, exit 7 | PASS | Durable result observed during downtime; original Job ID Failed |
| Pending queue recovery | PASS | Existing CPU E2E plus new CUDA queued pair |
| Exactly-once execution | PASS | Start/completion markers and final logs show no duplicate payload |
| GPU resource release | PASS | No test Compute process after cleanup; graphics occupancy retained |
| External occupancy protection | NOT TESTED | Already covered by Stage B.2; not repeated |
| Remote GPU recovery | NOT TESTED | Explicitly outside B.3 |
| Native tmux executor recovery | NOT TESTED | Explicitly outside B.3 |
| Logout/linger/boot persistence | NOT TESTED | Explicitly outside B.3 |

## Regression and source review

The targeted existing tests passed:

- `process_executor_recovers_offline_success_after_daemon_sigkill`
- `process_executor_recovers_offline_failure_exit_code_after_daemon_sigkill`
- `process_executor_recovers_pending_queue_after_daemon_sigkill`

Source review confirms recovery order: a live runner is re-adopted; a durable
terminal result is reconciled before cleanup; missing runner/result evidence is
handled fail-closed as Failed. No source modification was required in this
stage.

## Cleanup and safety

The isolated test services, supervisors, payloads, and test ports were stopped
after verification. The local RTX 3060 had no test Compute process afterward.
The pre-existing unrelated desktop/gflow processes were not terminated. No
remote GPU, driver, CUDA installation, sudo, linger change, formal service, or
Mojito modification was used.

## Remaining limits

The result does not establish Level 0 recovery for a service cgroup that kills
the payload, a complete supervisor failure, a remote host, native tmux jobs, or
last logout/reboot. Those cases require separate evidence and must not be
inferred from this report. Unattended research remains outside the accepted
scope.

## Final conclusion

**STAGE B.3 ACCEPTED — TEST DESIGN CORRECTED.** The corrected local process
executor test demonstrates offline completion recovery for real CUDA success,
real CUDA failure, and a persisted queued job without duplicate execution or
GPU leakage. This is a bounded supervised acceptance, not unrestricted
production readiness.
