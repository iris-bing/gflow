# R03 Unexpected Daemon Failure Recovery Report

Date: 2026-12-10/11 (UTC test execution)
Baseline: `b6ab9d9e96352f14797a5ce3b11b6aa0310ae34a4`
Branch: `fix/r01-job-lifecycle-reconciliation`
Scope: isolated direct-hosted daemon, process executor, CPU-only
Test/plan commit: `ce6ca00` (`test: verify daemon crash recovery`)

## Executive Summary

**R03 ALREADY SUPPORTED — LEVEL 0 within the verified CPU-only scope.**

The current R01-Q/R02 fork survived controlled SIGKILL of the isolated daemon.
Detached process runners continued independently, retained their Job IDs, and
were re-adopted by a manually started replacement daemon. Durable success and
non-zero exit results were reconciled without re-execution. A queued sibling
waited for the adopted runner to release the group-concurrency slot. Two
bounded crash/restart cycles also completed with one execution only.

No production source change was required. R03 adds focused E2E evidence and
does not implement R04 automatic stale-instance cleanup or R05 persistence
services. This is not an unattended-recovery or real-GPU acceptance.

## Historical failure evidence

The historical production POC recorded Level 2: after a daemon SIGKILL, the
CUDA child completed and GPU protection prevented duplicate allocation, but the
scheduler lost tracking, stale-instance protection blocked a second start, and
manual official cleanup plus restart was required. The hardening POC also saw
tmux completion callbacks remain uncertain after restart/crash.

R02 then verified that the current fork already has durable process-runner
metadata, result files, startup reconciliation, and normal SIGUSR2 handoff.
R03 specifically tests the missing boundary: no graceful shutdown at all.

## Current recovery architecture

The verified process path is:

1. Scheduler persists the Running transition before spawning a runner.
2. `ProcessExecutor` creates a detached session/process group and atomically
   writes runner metadata containing Job ID, PID, PGID, start time, and result
   path.
3. The runner writes an atomic durable result after payload exit.
4. A replacement daemon loads state, calls `recover_running_jobs` before its
   first scheduling pass, and distinguishes live runner, durable result, and
   missing evidence.
5. Live runners are adopted; completed results use the normal terminal
   transition path; missing/ambiguous evidence fails closed rather than being
   resubmitted.

The metadata PID check includes PGID and Linux process start time, reducing PID
reuse risk. The replacement is started manually in R03; automatic fault
detection and stale-instance remediation remain R04.

## Minimal reproduction and runtime evidence

All tests used unique temporary config/data/runtime/log directories and direct
daemon children. The test helper verified the exact daemon child PID, sent only
SIGKILL to that PID, waited for the health endpoint to disappear, then started
the replacement through the existing direct test path. Representative test
daemon PID was `472509`; all PIDs were ephemeral isolated-test processes.

| Scenario | Job evidence | Result |
|---|---|---|
| Running job during daemon SIGKILL | Job 1; detached runner survived and same Job ID finished | PASS |
| Successful job completed while daemon offline | Job 1; result artifact contained exit code 0 before replacement | PASS |
| Failed job completed while daemon offline | Job 1; durable result contained exit code 7; replacement state was Failed | PASS |
| Running + queued job | Jobs 1/2; group limit 1; Job 2 waited until Job 1 finished | PASS |
| Two bounded SIGKILL/restart cycles | Job 1; one start and one finish marker | PASS |

The focused serial command passed 5/5 tests. The individual offline-success
test also passed after the initial multi-test run exposed a timing-sensitive
10-second observation window; the evidence wait was widened to 20 seconds,
without changing production behavior.

## Crash window analysis

| Window | Evidence level | Result |
|---|---|---|
| Running transition persisted before runner launch | Source analysis + existing scheduler tests | PASS by design; not separately crash-injected |
| Immediately after runner launch | E2E SIGKILL while Running | PASS; runner survived and was adopted |
| Payload completes while daemon offline | E2E, success and exit 7 | PASS; durable result recovered |
| Completion event not yet consumed | E2E offline result path | PASS; normal reconciliation finalized it |
| Terminal state persistence timing | Source analysis + full regression suite | NOT separately crash-injected |
| Unknown/missing runner evidence | Source analysis and existing fail-closed path | PASS policy; no auto-resubmission |
| Repeated recovery | E2E, two bounded cycles | PASS |

No crash was injected into a shared server, formal service, real GPU process,
or tmux-hosted daemon in this round.

## Root-cause and patch decision

The current fork did not reproduce the historical Level 2 process-executor
failure. The existing durable runner and startup reconciliation mechanisms are
sufficient for the tested direct/process path. Therefore no core source patch,
new scheduler, recovery service, stale-lock cleaner, or automatic resubmission
was added.

The historical tmux/configuration-coupling issue remains a separate bounded
limitation: tmux crash recovery was not re-certified in R03. That limitation
belongs in further acceptance work, not a speculative R03 patch.

## Before / After

| Capability | Before | After | Evidence |
|---|---|---|---|
| Runner Survival after SIGKILL | Level 2 historical evidence | PASS, direct/process CPU-only | running-job SIGKILL E2E |
| Running Job Re-adoption | Tracking loss historically | PASS | replacement logs and same Job ID |
| Job ID Preservation | Not reliable after crash | PASS | all crash E2Es query original ID |
| Offline Successful Completion | Historical tracking uncertainty | PASS | durable exit code 0 artifact |
| Offline Failed Completion | Not accepted | PASS | durable exit code 7 and Failed state |
| Exit Code Recovery | Not accepted | PASS for 0 and 7 | result artifact + final state |
| Pending Queue Recovery | Manual cleanup historically required | PASS in direct/process path | group limit 1 E2E |
| Duplicate Execution Prevention | Safe resource protection only | PASS | one start marker; no resubmit |
| Crash Consistency | Partially understood | PASS for tested windows; bounded elsewhere | window matrix |
| Resource Safety | PASS with tracking loss | PASS in tested CPU path; GPU not retested | unchanged accounting + queue test |
| Manual stale-instance Cleanup | Required historically | Not needed for direct test flock restart; still required boundary for R04/other hosting | manual replacement evidence |
| Crash Recovery Level | Level 2 | Level 0, bounded CPU-only scope | five E2Es |

## Resource safety and unknown state

- No external or real GPU was used.
- No daemon PID outside the isolated test sandbox was signalled.
- Detached runner ownership was retained until durable completion was observed.
- PID, PGID, and start-time validation prevent adopting a recycled process.
- Missing or invalid metadata/result evidence follows the existing fail-closed
  path; it is not automatically resubmitted or marked successful.
- R01-Q GPU availability reconciliation and R02 queue/restart behavior remain
  unchanged and were rerun.

## Regression and review results

R03 focused evidence: 5 passed, 0 failed, 18 filtered.
R02 compatibility: 2 passed, 0 failed.
Durable handoff regression: 1 passed, 0 failed.
R01-Q regression: 1 passed, 0 failed.

Final verification passed after the test changes:

- `cargo fmt --all --check`: PASS.
- `cargo test --locked --all-features --workspace`: PASS — 412 unit tests,
  23 daemon E2E tests, 17 integration tests, and 18 documentation tests;
  3 documentation tests ignored by existing annotations.
- `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`:
  PASS.

One full-suite run exposed a pre-existing timing-sensitive liveness assertion;
the existing test passed in isolation and the final full-suite run passed after
the R03 pending-queue test was made state-based and given an 8-second CPU
runner. No production code was changed.

This is an explicit self-review; no independent reviewer agent was available.
The review checks identity validation, no duplicate execution, queue ownership,
stop/cancel compatibility, private-data exclusion, and R04/R05 scope control.

## Remaining limitations and R04 dependencies

Not accepted in R03: real CUDA/GPU recovery, native tmux crash recovery,
systemd service recovery, SSH outage recovery, logout/reboot recovery, power
loss, SIGKILL during every theoretical persistence instruction, automatic
stale-instance cleanup, and unknown-state automatic recovery.

R04 must address safe detection and operator/service handling of stale daemon
instances. It must preserve the current fail-closed rule and must not turn the
manual replacement tested here into an automatic resubmission mechanism.

R05 remains responsible for supported user-level persistence and host lifecycle
acceptance. Mojito and formal production deployment are not authorized by this
report.

## Rollback and acceptance decision

Rollback is a normal revert of the R03 test/report commits; no public history
rewrite or force push is needed. No core source rollback is required because
production code was unchanged.

**R03 ACCEPTED — LEVEL 0 within verified CPU-only scope.**

The accepted operating scope is: manually started replacement daemon, isolated
direct hosting, process executor, CPU-only jobs, durable runner metadata/result,
and no automatic stale-instance handling. This does not claim unattended
research readiness.
