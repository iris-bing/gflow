# R02 Normal Daemon Restart Recovery

Date: 2026-12-10<br>
Baseline: `v0.4.19-research.0` (`e3a5e2757e5d1f83a54203c1756d4aea2f5397a4`)<br>
Branch: `fix/r01-job-lifecycle-reconciliation`
Implementation commit: `69e8d71` (`fix: preserve jobs across normal daemon restart`)

## Executive Summary

R02 is **ACCEPTED — LEVEL 0 within the verified direct-hosted,
process-executor, CPU-only maintenance scope**. The normal `gflowd restart`
path now uses the existing SIGUSR2 handoff semantics: state is saved, managed
runner processes remain alive, the replacement daemon reloads durable metadata,
and completion evidence is reconciled without re-submission.

This is not a claim about SIGKILL/power loss, stale-instance recovery, systemd
service restart, real GPU execution, or unattended research. Those remain R03–R05
scope.

## Historical evidence and official semantics

The previous reports recorded a normal restart that terminated a running job
(Level 1) while a pending job later resumed. The production-hardening report
also recorded that native process recovery can re-adopt a live runner or recover
a durable result, but that the old restart command used the destructive path.

Source inspection established the actual semantics:

- `reload` sends SIGUSR2; shutdown saves state and deliberately skips
  `executor.shutdown()`, allowing runner handoff.
- `stop` sends SIGTERM/SIGINT/SIGHUP; shutdown calls `executor.shutdown()` and
  terminates managed process groups. Explicit cancellation is unchanged.
- Before this change, `restart` was literally `down` followed by `up`, so it
  inherited stop's terminating behavior.

The existing reload path is the official native preservation mechanism. R02
promotes that mechanism to the normal maintenance restart path for direct and
tmux hosting instead of creating a second recovery framework.

## Minimal reproduction and RED evidence

The new regression `normal_restart_preserves_running_process_job` was first
run on the R01-Q candidate before the restart change. It submitted Job 1 with a
durable process runner, recorded its runner PID, invoked `gflowd restart`, and
required the same Job ID to reach `Finished` with exactly one start and one
finish marker. The baseline log showed:

```text
Initiating graceful shutdown signal="SIGTERM"
Terminating managed job processes
```

The test then timed out waiting for `Finished`: **RED**. This was a target
behavior failure, not a build, dependency, or port-binding failure.

## Root cause

The root cause was the command dispatch in `src/multicall/gflowd/commands.rs`:
the `Restart` arm called `down::handle_down()` followed by
`up::handle_up()`. The shutdown signal path interpreted that as an explicit
termination and invoked `ProcessExecutor::shutdown()`, which terminates the
managed process group. The daemon's existing durable runner and journal
recovery code could not re-adopt a runner that this path had already killed.

A second test-fixture issue was found during reproduction: the direct test
host must pass the internal lock flag. The fixture was corrected to model the
real direct hosting mode; no production behavior was inferred from the faulty
fixture.

## Minimal fix

Added `src/multicall/gflowd/commands/restart.rs` and routed the `Restart` arm to
it:

- direct hosting verifies the daemon identity, sends SIGUSR2, waits for the
  daemon flock to be released, then starts the replacement with the requested
  options;
- tmux hosting reuses the existing `reload` handoff implementation;
- active systemd user services retain their existing stop/start behavior and
  are explicitly not included in the Level 0 claim;
- explicit `stop` and job cancellation remain terminating operations;
- if the direct daemon identity no longer matches, restart fails closed rather
  than signalling a recycled PID.

The flock-release wait is intentional: a test-hosted child can briefly remain
as a zombie after releasing the lock, so process existence alone is not used to
block a safe replacement.

## GREEN and runtime evidence

The following CPU-only isolated tests passed after the fix:

| Test | Evidence | Result |
|---|---|---|
| `normal_restart_preserves_running_process_job` | Job 1 kept its ID; replacement daemon re-adopted its runner; one `start` and one `finish` marker | PASS |
| `normal_restart_preserves_pending_process_job` | Job 1 Running and Job 2 Queued under group limit 1; both finished after handoff in order | PASS |
| `process_executor_re_adopts_after_daemon_handoff` | Existing live-runner and offline durable-result recovery test | PASS |
| `job_failing_between_gpu_polls_frees_gpu_for_next_pass` | Existing R01-Q regression | PASS |

The handoff logs include `Leaving managed job runners alive for reload adoption`,
then replacement startup logs `Re-adopted running job runner` and
`Recovered completed job runner result`. The tests also verify no payload
re-submission by counting the unique start marker.

## Before / After

| Capability | Before | After | Evidence |
|---|---|---|---|
| Running Job Survival | Level 1 termination | PASS in verified direct/process scope | running-job restart regression |
| Job Reattachment | Not available through restart | PASS | durable runner re-adoption |
| Job ID Preservation | Not verified after termination | PASS | same Job 1 queried after replacement |
| Completion During Restart | Historical tracking risk | PASS in CPU-only handoff | durable result recovery test |
| Exit Code Recovery | Not reliable through destructive restart | PASS for durable success result | replacement logs and terminal state |
| Pending Queue Recovery | Queue resumed after termination | PASS without terminating Running job | running + queued regression |
| Duplicate Execution Prevention | Safe termination only | PASS in tested path | one start marker; no re-submit |
| GPU Resource Safety | PASS in prior R01/P0C scope | Preserved by unchanged scheduler/executor paths; real GPU not retested | source review + R01-Q regression |
| Normal Restart Recovery Level | Level 1 | Level 0, bounded scope | R02 CPU-only evidence |

## Regression results

Focused R02 regressions, existing durable handoff coverage, and the R01-Q
regression all passed. Final workspace verification also passed: 412 unit
tests, 18 daemon E2E tests, 17 integration tests, and 18 documentation tests;
3 documentation tests remained ignored by their existing annotations. No real
GPU test was authorized or used.

## Resource safety and compatibility review

- No automatic re-submission was added.
- Direct restart checks daemon identity before signalling.
- Unknown or mismatched direct daemon identity fails closed.
- The durable runner metadata and result files remain the source of truth.
- Explicit stop/cancel still terminate managed process groups.
- R01-Q scheduling behavior is unchanged and its focused regression passes.
- tmux behavior delegates to the existing handoff implementation. The final
  workspace run passed the existing tmux-hosted daemon lifecycle and tmux
  executor E2E coverage; a separate tmux restart-preservation regression was
  not added in R02.
- Systemd active-service restart remains a documented limitation.

## Recovery level and remaining limitations

Final recovery level: **Level 0 for direct/process CPU-only normal maintenance
restart**.

Not tested or not accepted here: real CUDA/GPU recovery, active systemd user
service restart, host reboot/logout recovery, SIGKILL/power-loss recovery,
stale-instance cleanup, unknown execution state auto-recovery, and tmux runtime
re-certification. These are not silently promoted to PASS and remain R03–R05
dependencies.

## R03 dependency and rollback

R03 still owns unexpected daemon failure. The new path must not be used as a
claim that SIGKILL recovery is solved. Rollback is a normal revert of the R02
commit; the prior R01-Q branch remains recoverable at its existing commits, and
no history rewrite is needed.

## Review and acceptance

The final net diff was reviewed separately for lifecycle correctness, identity
checking, resource safety, CLI compatibility, preservation of stop/cancel
semantics, and scope. This is a self-review; no independent reviewer agent was
available.

**R02 ACCEPTED — LEVEL 0 within verified operating scope.**

This acceptance does not authorize a production deployment, Mojito changes,
real GPU validation, or automatic start of R03.
