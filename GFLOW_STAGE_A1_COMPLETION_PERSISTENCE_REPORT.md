# gflow Stage A.1 — Completion Persistence and Crash Consistency

Date: 2026-12-11<br>
Branch: `fix/r01-job-lifecycle-reconciliation`<br>
Scope: CPU-only local daemon; no GPU, remote host, systemd, sudo, Mojito, or Job 11 work.

## Decision

**STAGE A.1 ACCEPTED within the verified direct/process CPU-only scope.**

This fixes the Job 10 completion-persistence crash window. It does not promote
Stage A to unattended research readiness and does not assess Stage A.2 or Stage B.

## Root cause and baseline evidence

The previous Job 10 trace showed the following order:

1. The payload exited with code 0 and wrote its durable runner result.
2. gflowd processed the completion event and changed Job 10 to `Finished` in memory.
3. `executor.cleanup()` removed the runner result and metadata.
4. The daemon was replaced before the later dirty-state save completed.
5. The replacement loaded Job 10 as `Running`, found no live runner or durable result,
   and conservatively marked it `Failed`.

The source call chain confirmed the ordering:
`JobExecutionFinished -> finish_job/fail_job -> mark_dirty -> executor.cleanup`,
while state persistence was deferred to the event loop/background saver.

## Implementation

The minimal fix is persist-before-cleanup:

- `save_state()` now returns success/failure, including journal fallback writes.
- `save_state_if_dirty()` clears `dirty` only after a successful save.
- All terminal cleanup paths (finish, fail, explicit fail, timeout, and running-job
  cancel) call one helper that persists the terminal state before deleting runner
  evidence.
- On persistence failure, the helper logs the failure and retains runner evidence so
  a replacement daemon can reconcile it; it never guesses or resubmits the job.

No scheduler, queue, GPU resource manager, executor protocol, or Mojito code was added.

## Verification evidence

### Focused CPU daemon recovery

The following existing E2E tests passed after the fix, outside the sandbox because
their authorized test harness controls transient daemon/process groups:

- `process_executor_recovers_offline_success_after_daemon_sigkill` — PASS; exit 0,
  replacement recovered the completed job and cleaned evidence only after the state
  snapshot was written.
- `process_executor_recovers_offline_failure_exit_code_after_daemon_sigkill` — PASS;
  exit 7 recovered as `Failed`, with no false success.
- `process_executor_recovers_pending_queue_after_daemon_sigkill` — PASS; pending
  work remained queued and was not duplicated during recovery.
- `process_executor_re_adopts_after_daemon_handoff` — PASS; surviving runner was
  re-adopted and completed once.

The test logs included the new ordering: `Job ... transitioned to Finished/Failed`,
then `Saved state ... state.msgpack`, followed by terminal completion handling.

### Regression and safety checks

- `cargo check --workspace` — PASS.
- `cargo fmt --all` — PASS.
- Existing R01–R04 daemon recovery tests above — PASS.
- The test-only `terminal_cleanup_waits_for_durable_persistence` regression fixture
  covers an unavailable state and journal writer and asserts cleanup is not invoked.
- No GPU or remote test was run, and no existing desktop or server process was touched.

The first in-sandbox E2E attempt was blocked by the sandbox's process-control policy
(`Operation not permitted`); the same authorized tests then passed with sandbox-outside
execution. This is an execution-environment limitation, not a gflow failure.

## Before / after

| Capability | Before | After | Evidence |
|---|---|---|---|
| Successful completion persistence | Job 10 could regress to Failed after crash | ACCEPTED in direct/process CPU scope | Offline success recovery |
| Nonzero completion persistence | Existing recovery behavior | PASS, exit 7 preserved | Offline failure recovery |
| Persistence failure handling | Cleanup could remove evidence first | Evidence retained, fail-closed | Regression fixture |
| Duplicate execution protection | PASS in prior scope | Retained | Queue/re-adoption recovery |
| GPU safety | PASS in prior scope | Unchanged; not retested | Scope boundary |
| Stage A overall | Conditional acceptance | Still conditional | Stage A report remains authoritative |
| Unattended research | NO-GO | NO-GO | GPU/systemd/logout/Job 11 remain out of scope |

## Remaining gaps

- Job 11 systemd cgroup behavior remains unresolved and explicitly untested here.
- tmux executor completion-persistence coverage is not expanded in this stage.
- Systemd, logout, reboot, GPU, remote-host, and unattended research acceptance remain
  outside this task.
- The official upstream public documentation advertises systemd crash restart and
  running-job recovery, but no upstream change specifically addressing this
  persist-before-cleanup ordering was identified in the available investigation.
  The GitHub API commit query was unavailable from this environment; no upstream code
  was merged or installed.

## Recommendation

**Do not advance to Stage A.2/B or formal research deployment based on this report.**
The Job 10 crash-consistency defect is resolved for the tested direct/process CPU-only
scope. Keep the overall acceptance at supervised/conditional until the separately
authorized environment, GPU, systemd, and Job 11 boundaries are addressed.
