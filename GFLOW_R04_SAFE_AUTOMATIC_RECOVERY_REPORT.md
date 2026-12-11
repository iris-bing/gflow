# gflow R04 Safe Automatic Recovery Report

Date: 2026-12-10
Branch: `fix/r01-job-lifecycle-reconciliation`
Baseline: `2a04d50357ef38fff49a14289a4521bf10ebd18b` (R03 accepted)
Scope: isolated CPU-only direct-hosted daemon with process executor

## 1. Executive summary

**R04 ACCEPTED — SAFE AUTOMATIC RECOVERY within verified CPU-only scope.**

The selected solution is the new native `gflowd supervise` command. It owns a
separate runtime `flock`, starts the existing direct daemon, waits for the
exact child it spawned, records recovery events, and starts a bounded number of
replacements after unexpected exits. It does not own jobs, GPU reservations,
runner metadata, journals, or completion state. R03's durable runner adoption
therefore remains the only job-recovery mechanism.

The controlled E2E suite verified automatic recovery without manually starting
a replacement daemon: running and queued jobs recovered, offline success and
exit-code-7 failure results were adopted, repeated crashes remained idempotent,
duplicate supervisors were rejected, `gflowd stop` did not restart the daemon,
and normal `gflowd restart` continued to preserve the Job ID. No real GPU was
used or newly authorized.

This is not a claim of unrestricted production readiness. The verified mode is
direct hosting + process executor + CPU-only + a foreground supervisor. tmux
crash recovery, systemd cgroup behavior, supervisor persistence across logout,
host reboot, power loss, GPU/NVML failure, and R05 production service
deployment remain outside this acceptance.

## 2. Existing recovery mechanism

R03 already provided the important safety property: a detached process runner
survives daemon SIGKILL, writes atomic metadata and a durable result, and is
re-adopted by the replacement daemon without resubmission. Direct hosting uses
an exclusive kernel `flock` plus PID/PGID/start-time identity checks; a crash
releases the lock automatically, so a stale lock file is not proof of a live
instance.

The official upstream material at the checked `upstream/main` revision
documents optional systemd-user hosting with `Restart=on-failure`, and the
existing fork already exposes `gflowd service install`. No upstream native
foreground supervisor, stale-instance auto-recovery command, or cross-host
recovery coordinator was identified. Installing/enabling systemd was outside
this task and was not performed.

## 3. Candidate comparison

| Candidate | Existing mechanism | Runner survival | Automatic recovery | Complexity | Decision |
|---|---|---:|---:|---:|---|
| Native direct + `flock` | Existing direct daemon lock and identity checks | PASS | No | Low | Keep as foundation |
| Native systemd user service | Existing generated unit, `Restart=on-failure` | Not validated in this environment | Likely for process exit | Low | Documented, not installed |
| Native tmux hosting | Existing tmux daemon session | Existing lifecycle only | Not safely established after crash | Medium | Outside R04 acceptance |
| Minimal `gflowd supervise` | New bounded child supervisor | Reuses R03 | PASS in tested scope | Low | Selected |
| Core scheduler patch | Not needed by observed root cause | N/A | N/A | High | Not required |

## 4. Implementation changes

- Added `gflowd supervise` with `--max-restarts` (default 3) and
  `--restart-delay-secs` (default 1).
- Added a separate `gflowd-supervisor.lock`; it is never confused with or
  deleted as the daemon lock.
- The supervisor launches the existing direct daemon command with the existing
  config and executor settings, then waits for that exact child process.
- Unexpected child exit triggers a bounded delayed replacement. The supervisor
  refuses recovery if the daemon lock is still held and stops after the retry
  limit rather than entering a crash loop.
- Recovery evidence is appended to the existing data log directory as
  `gflowd-recovery.jsonl`, including event, old/new PID when available, attempt,
  reason, and supervisor PID.
- `gflowd stop` writes an explicit stop request and signals only the verified
  daemon identity when a supervisor owns the instance. `gflowd restart` routes
  the existing SIGUSR2 handoff through the supervisor, avoiding competing
  replacement starts.
- No Job Queue, GPU State, Reservation Manager, Journal, or experiment
  resubmission logic was added.

## 5. Recovery safety contract

Automatic replacement is permitted only when the supervisor still owns its
single-instance lock, its exact child has exited, the daemon lock is released,
the validated command/config remains the same, and retry budget remains. A live
child is never replaced merely because health is temporarily unreachable. A
held daemon lock, duplicate supervisor, unknown identity, startup failure, or
exhausted budget fails closed and leaves state/evidence intact.

An explicit supervisor SIGTERM/SIGINT or `gflowd stop` is terminal and is not
restarted. Normal `gflowd restart` uses the existing handoff and lets the one
supervisor start exactly one replacement. The supervisor never automatically
resubmits a job whose state is uncertain.

## 6. Automatic recovery E2E

All tests used a unique temporary XDG config/data/runtime directory, a loopback
port, direct daemon hosting, process executor, and CPU-only shell jobs. The
daemon PID was obtained from `/health`; each crash targeted only that exact PID
with SIGKILL. Exact ephemeral PID values are intentionally not committed; the
tests assert that the replacement `/health` PID differs from the old PID.

| Scenario | Result | Evidence |
|---|---|---|
| Running Job A + queued Job B after daemon SIGKILL | PASS | Job ID/state preserved; A marker occurred once; B started only after A |
| Job completes while daemon is unavailable | PASS | Durable success result adopted; marker occurred once |
| Job fails while daemon is unavailable | PASS | Durable `exit_code:7` adopted as Failed; marker occurred once |
| Repeated daemon failure | PASS | Existing R03 repeated-crash path plus bounded supervisor replacement |
| Duplicate recovery trigger / supervisor | PASS | Second supervisor rejected by its own flock; first daemon stayed healthy |
| Explicit stop | PASS | `gflowd stop` stopped supervisor/daemon and no restart occurred after 2 seconds |
| Normal restart compatibility | PASS | `gflowd restart` routed through supervisor; Job ID and single execution preserved |
| Crash-loop limit | PASS | Port-occupied child failed; two attempts recorded, then `recovery_exhausted` |

## 7. Stale-instance and negative tests

- Direct daemon stale lock behavior remains covered by the existing lifecycle
  tests: an unheld lock is safe to reacquire, and a PID/start-time mismatch is
  not signaled.
- The new supervisor does not delete daemon locks or state. It refuses to
  recover while the daemon lock remains held.
- A healthy child is not replaced; temporary endpoint unreachability is not
  treated as proof that the child exited.
- Duplicate supervisor startup fails at the supervisor flock and does not
  signal the daemon.
- A port-occupation startup failure exercises bounded retry and stop-loss.
- Unknown GPU state, inaccessible state directory, tmux session identity,
  SSH outage, and systemd cgroup behavior were not injected; the supervisor's
  policy for such ambiguity is fail closed, with no resubmission.

## 8. Before / After

| Capability | Before R04 | After R04 | Evidence |
|---|---|---|---|
| Daemon failure detection | Manual replacement required | Supervisor waits on exact child | `gflowd supervise` E2E |
| Automatic daemon restart | Unsupported | PASS, bounded, direct/process | running-job and crash-loop tests |
| Running Job recovery | R03 PASS after manual start | PASS without manual start | Job ID/marker assertions |
| Offline completion recovery | R03 PASS after manual start | PASS without manual start | success + exit code 7 |
| Manual stale-instance cleanup | Not needed for direct flock, needed in historical tmux cases | Not needed in verified direct scope | lock and duplicate tests |
| Duplicate daemon prevention | PASS | PASS | daemon flock + supervisor flock |
| Recovery idempotency | R03 manual cycles PASS | PASS with repeated automatic replacement | marker uniqueness |
| Explicit stop handling | PASS | PASS | `gflowd stop` test |
| Normal restart compatibility | R02 PASS | PASS under supervisor | restart E2E |
| Crash-loop protection | Not available | PASS: finite retry budget | port-occupied test |
| Unknown state handling | Fail closed in daemon recovery | Fail closed; no restart while lock/live child is ambiguous | safety contract/code path |
| GPU resource safety | PASS in prior evidence | No GPU path changed; prior PASS retained | no GPU tests in R04 |
| Human intervention required | Required after crash | Not required for verified direct/process CPU-only crash | six R04 E2E tests |

## 9. Regression and review

Final verification after implementation:

- `cargo fmt --all --check`: PASS.
- `cargo test --locked --all-features --workspace`: PASS — 412 unit tests,
  29 daemon E2E tests, 17 integration tests, and 18 documentation tests;
  3 documentation tests ignored by existing annotations.
- `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`:
  PASS.
- `git diff --check`: PASS.
- R01-Q, R02 normal restart, R03 crash recovery, process executor, tmux
  executor, cancellation, timeout, and GPU accounting tests remained in the
  workspace suite.

Independent self-review found no second scheduler state, resubmission path,
unverified signal target, lock deletion, or GPU allocation change. A separate
reviewer agent was not available in this session; this limitation is recorded
rather than implied away.

## 10. Remaining limitations and R05 dependencies

- The supervisor itself is a foreground process; its own persistence and
  logout independence are R05 concerns.
- No formal systemd unit was installed or enabled, and `linger` was not changed.
- Native tmux executor/hosting crash recovery remains bounded by the historical
  tmux findings and is not promoted by this direct/process result.
- Real CUDA/NVML failure recovery and GPU reservation recovery were not tested
  because R04 had no real GPU authorization.
- Health endpoint hangs, SSH interruption, state-directory failure, PID reuse,
  and port collision are fail-closed cases; only port collision and duplicate
  identity/lock paths were directly exercised.
- The implementation does not claim host reboot, power-loss, or unrestricted
  unattended research readiness.

## 11. Commit, rollback, and acceptance

Implementation and test changes are intended for one R04 implementation
commit, followed by a separate report/roadmap commit. The rollback method is
to revert those R04 commits; the R01-Q/R02/R03 commits remain intact. No
Mojito files or formal services were changed.

Acceptance decision: **R04 ACCEPTED — SAFE AUTOMATIC RECOVERY within verified
CPU-only scope.** R05 remains frozen/open and must separately address durable
supervisor hosting, login/logout/reboot semantics, and production operations.
