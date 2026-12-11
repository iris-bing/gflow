# Final CPU Safety Gate Report

Date: 2026-12-11
Branch: `fix/r01-job-lifecycle-reconciliation`
Scope: local CPU-only; isolated user-systemd service; no GPU, remote host,
Mojito, linger, sudo, reboot, or formal production service

## Executive Summary

**FINAL CPU SAFETY GATE — PASS.** The five CPU safety gates that directly
protect a later GPU test passed after two minimal fixes:

1. Adopted-daemon forced-stop now re-verifies identity and propagates SIGKILL
   errors.
2. Daemon lock identity now carries a non-secret SHA-256 binding over XDG
   instance paths, config sources, `GFLOW_*` environment, and startup
   overrides. A supervisor rejects a live daemon from a changed config,
   executor, or GPU override.

No duplicate daemon, duplicate Job, PID-reuse signal, unreported runner, or
unsafe cleanup was observed. This result authorizes only a separately reviewed
Stage B GPU acceptance; it does not claim GPU, remote, logout, reboot, or
unattended production readiness.

## Gate matrix

| Gate | Required capability | Result | Evidence |
|---|---|---|---|
| G1 | Adopted Daemon Safe Termination | FIXED AND PASS | SIGTERM identity check; forced path re-checks identity, checks kill result, and reports a still-alive daemon |
| G2 | Instance / Config / Allowlist Binding | FIXED AND PASS | Binding unit test; changed executor/config supervisor E2E rejected adoption; same instance adoption passed |
| G3-A | systemd Job Cancel Cleanup | PASS | Isolated systemd Job 1 -> Cancelled; child PID exited |
| G3-B | systemd Job Timeout Cleanup | PASS | Isolated systemd Job 2 -> Timeout; child PID exited |
| G3-C | systemd Explicit Stop Cleanup | PASS | Adopted Job 3; service stop removed supervisor, daemon, and payload; unit inactive |
| G3-D | Recovery After Daemon Adoption | PASS | Supervisor PID 652409 -> 654311; daemon PID 652420 preserved; adoption event recorded |
| G4 | Effective Nested Crash-loop Bound | PASS | Inner 2 replacements then recovery_exhausted; outer systemd stopped after NRestarts=3, ActiveState=failed |
| G4 | Maintenance Restart Budget | PASS | Existing normal-restart compatibility test and full serial regression |
| G5 | Persist-before-cleanup Safety | PASS | Exact terminal cleanup fixture; evidence retained when persistence unavailable |
| G5 | Completion Crash Consistency | PASS | Re-adoption, exit 0, exit 7, pending queue, and no-duplicate recovery tests |
| Regression | Complete Serial Workspace Tests | PASS | 416 unit, 32 daemon E2E, 17 integration, 21 doctests; 3 doctests ignored; 0 failures |
| Cleanup | No Residual Test Processes | PASS | Temporary units, blocker, payloads, ports, symlinks, and directories removed |

## Real defects and minimal fixes

### G1

Before the fix, the adopted-daemon timeout path called SIGKILL without a
second identity check and ignored the signal return value. The path now checks
PID, PGID, and start time immediately before SIGKILL, returns the OS error, and
fails if the process remains alive. The original SIGTERM path already verified
identity and retained that behavior.

### G2

Before the fix, PID/PGID/start-time identity did not prove that a daemon
belonged to the supervisor's configuration. A supervisor using a changed
config in the same XDG runtime could have adopted the live daemon. The lock
identity now stores only a SHA-256 digest, not config contents. The digest
covers instance directories, config source paths and bytes, relevant
environment, and explicit daemon overrides. Missing or mismatched binding
fails closed.

The daemon now loads and validates configuration before acquiring its lock, so
the recorded binding matches the effective startup arguments. Same-instance
adoption remains allowed; a changed executor/config or GPU override is rejected.

## Red/Green and systemd evidence

The Stage A.2 RED reproduction remains valid: `KillMode=control-group`
removed daemon, runner, and payload after supervisor failure. The Stage A.2
GREEN behavior remains valid with `KillMode=process` and identity adoption.

This gate used a separate service with private config/data/runtime directories
and loopback ports. Results:

- Job 1 cancellation: `Cancelled`; owned child exited.
- Job 2 short timeout: `Timeout`; owned child exited.
- Job 3 was running during supervisor SIGKILL; replacement adopted the original
  daemon PID, then explicit service stop removed daemon and payload.
- Recovery evidence recorded `daemon_adopted` and `explicit_stop`; no
  automatic resubmission occurred.
- A separate port-blocked service produced three outer starts. Each supervisor
  exhausted its two inner replacements; the final service was `failed` with
  `NRestarts=3`.

## Completion persistence

Source review confirmed that terminal transitions call `save_state()` before
executor cleanup; state dirty is cleared only after a successful state or
journal write. Atomic state serialization, journal fallback, and failure
retention are covered by existing tests. The deterministic fixture
`terminal_cleanup_waits_for_durable_persistence` passed.

The verified boundary is daemon crash consistency. Host reboot, power loss, and
filesystem hardware durability are not tested and are not represented as PASS.

## Full regression and review

Final command:

```
cargo test --locked --all-features --workspace -- --test-threads=1
```

Result: 416 unit tests, 32 daemon E2E tests, 17 integration tests, and 21
documentation tests; 3 documentation tests ignored; 0 failures.

Additional final checks:

- `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`: PASS
- `cargo fmt --all --check`: PASS
- `git diff --check`: PASS

The first full serial attempt exposed two timing-sensitive daemon failures.
Both exact tests passed when rerun individually, and the final complete serial
run passed after the binding/safety changes. The earlier failures are retained
as test evidence, not hidden.

## Limitations and Stage B readiness

This PASS is limited to local CPU process-executor and isolated user-systemd
lifecycle safety. It does not verify:

- real CUDA/NVML/GPU allocation or external GPU occupancy;
- psu-ist or any remote host;
- SSH disconnect, last logout, linger, boot, reboot, or power loss;
- native tmux crash recovery;
- unattended research or formal production service deployment.

Recommendation: **Proceed to Stage B only with a fresh, explicit GPU budget and
supervised operation. Do not start Stage B automatically.** The minimum
suggested next authorization is one local GPU smoke/queue/recovery budget plus
one separately authorized remote GPU budget; exact minutes and UUIDs must be
approved before execution.

## Commit and rollback

This gate should be reviewed as one implementation/test/report commit on the
existing branch. Rollback is a normal revert of that commit; no force push,
merge, release, or Mojito change is required.
