# R01-Q Acceptance Criteria

R01-Q is accepted only when:

- the queued-job progression failure is reproduced against the tagged baseline;
- the identical regression passes on the focused patch;
- GPU availability is refreshed before scheduling and no duplicate allocation
  or premature release is introduced;
- cargo fmt, the locked all-features workspace tests, and Clippy pass;
- existing process and tmux executor coverage remains green;
- source, branch, PR, privacy, rollback, and review evidence are consistent.

R01-Q acceptance does not imply daemon restart/crash recovery, persistence,
automatic recovery, unattended research, or production readiness.

## R02 — Normal daemon restart recovery

R02 is accepted at Level 0 only for the verified direct-hosted,
process-executor, CPU-only maintenance path: `gflowd restart` must use the
SIGUSR2 handoff, preserve the runner and Job ID, recover durable completion
evidence, preserve pending work, and avoid duplicate execution. Explicit
`gflowd stop` remains terminating. Systemd service restart and unexpected
daemon failure are outside this acceptance and remain R03/R05 work.

## R03 — Unexpected daemon failure recovery

R03 is accepted at Level 0 only for the verified manually restarted,
direct-hosted, process-executor, CPU-only path. A controlled daemon SIGKILL
must leave the detached runner alive or preserve its durable result; a
replacement daemon must recover the original Job ID, final state and exit code,
preserve pending queue ownership, and avoid duplicate execution. Automatic
stale-instance cleanup, service restart, tmux crash recovery and real GPU
recovery remain outside this acceptance and belong to R04/R05 or final
production acceptance.

## R04 — Safe automatic recovery

R04 is accepted within the verified direct-hosted, process-executor, CPU-only
scope when `gflowd supervise` owns a separate single-instance lock, starts the
existing direct daemon, automatically replaces only its exact exited child,
reuses R03 durable runner recovery, preserves Job IDs and completion evidence,
and never resubmits jobs. The supervisor must bound retries, record recovery
evidence, reject duplicate supervisors, preserve explicit `gflowd stop`, and
route normal `gflowd restart` without competing replacement daemons.

R04 does not establish tmux crash recovery, systemd cgroup behavior, supervisor
persistence across logout/reboot, real GPU/NVML failure recovery, or
unattended production research. Ambiguous liveness, lock, configuration, state,
or GPU conditions must fail closed. R05 remains responsible for production
service persistence and operational deployment. R05's generated service must
host the existing `gflowd supervise` command with bounded outer restart policy
and explicit stop routing; a user-manager runtime denial is partial resolution,
not persistence PASS.

Stage A evidence refined this gate: external user-manager access is now
verified, but the default service cgroup behavior and completed-before-recovery
state reconciliation prevent a Level 0 or unattended-research claim. The
required decision is **CONDITIONAL** for supervised CPU use only until those
two recovery properties are resolved.

## Stage A.2 — Service cgroup safety

Stage A.2 is accepted at Level 0 only within the verified local CPU-only
systemd supervisor-crash scope when the generated unit preserves the separately
locked daemon and runners, a replacement supervisor adopts the verified daemon
identity, original Job IDs complete once, explicit stop remains terminal, and
the serial daemon regression suite is green. Unknown identity or lock state
must fail closed. This does not establish systemd logout/boot persistence, GPU
or remote recovery, or unattended research readiness.

## Stage B.2 — Remote GPU final acceptance

The remote GPU gate is conditional for supervised process-executor use only.
The verified boundary includes GPU allowlisting, real CUDA execution, shared
queueing from independent clients, external occupancy protection, SSH
disconnect independence, failure/cancel/timeout cleanup, daemon crash
recovery, and systemd-hosted supervisor crash recovery. A complete-daemon
downtime completion result is not accepted as Level 0 unless durable completion
is observed without terminating the payload. Native tmux, last logout, linger,
boot, reboot, and unattended research remain unverified.

## Stage B.3 — Offline completion recovery

Stage B.3 is accepted within the local RTX 3060 process-executor scope when
the failure injection kills only the daemon child, leaves the supervisor and
payload alive, observes a durable terminal result during daemon downtime, and
recovers the original Job ID and queue without resubmission or duplicate GPU
allocation. A whole-service stop is not a daemon-crash test and must be
classified separately. Remote, native tmux, logout/boot, and unattended
research remain outside this gate.

## Final CPU Safety Gate

The final CPU gate passes only when adopted-daemon stop re-checks identity
before forced termination, adoption binds to the expected instance/config and
daemon overrides, isolated systemd cancel/timeout/stop cleanup passes, adopted
daemon crash recovery passes, nested inner/outer retry reaches a terminal
failure state, completion evidence is retained on persistence failure, and the
complete serial workspace suite is green. This result authorizes only a fresh,
supervised Stage B GPU acceptance; it does not authorize autonomous research.

## Final release blocker remediation

F-001, F-002, and F-003 are remediated only when the remediation report records
deterministic baseline RED and patched GREEN evidence, complete serial CPU
regression, Clippy, formatting, and cumulative diff-check success. This means
readiness for independent re-review only; it is not release, GPU, or
autonomous-research approval.
