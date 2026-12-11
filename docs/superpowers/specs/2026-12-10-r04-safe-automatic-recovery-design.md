# R04 Safe Automatic Recovery Design

## Intent

R03 proved that the direct/process daemon can re-adopt durable runners after a
daemon crash, but required an operator to start the replacement daemon. R04
adds the smallest safe mechanism that starts that replacement automatically.
The supervisor recovers the scheduler process; it never resubmits an
experiment or owns scheduler state.

## Goals

- Detect an exited direct daemon and start one replacement.
- Reuse the existing direct `flock`, durable runner metadata, journal, and
  startup recovery path.
- Prevent duplicate supervisors and duplicate daemons.
- Bound crash-loop retries and preserve evidence after the limit.
- Preserve explicit stop semantics and fail closed while the daemon is still
  alive or its state is otherwise unknown.
- Verify running, offline-success, offline-failure, queued, repeated-crash,
  duplicate-trigger, explicit-stop, and normal-restart behavior in an isolated
  CPU-only environment.

## Non-goals and constraints

- No second Job Queue, GPU state database, reservation manager, or resubmission
  path.
- No changes to Mojito, formal systemd installation, linger, CUDA, or real GPU
  testing.
- No automatic recovery from an ambiguous state; the supervisor only acts on a
  child process it spawned and waited for.
- No claim for tmux hosting, logout, reboot, power loss, or production service
  persistence beyond the tested foreground supervisor scope.

## Approaches

1. **Native direct + flock only:** already prevents duplicate daemons and makes
   stale lock files harmless, but does not start a replacement. Retain as the
   daemon safety foundation.
2. **systemd user service:** the existing generated unit has `Restart=on-failure`
   and bounded delay, but installing/enabling it is outside R04 and its cgroup
   behavior was not authorized for production validation.
3. **Minimal native supervisor command (selected):** add `gflowd supervise`,
   which owns a separate flock, spawns the existing direct daemon, waits for its
   exact child, applies a small restart limit/backoff, and records recovery
   events. This is preferable to a shell watchdog because child identity and
   explicit stop handling stay in the same Rust process, while all job/GPU
   semantics remain in gflowd.

## Safety contract

The supervisor may restart only after its exact child has exited, its own
supervisor lock is still held, the configured command is unchanged, and the
restart budget remains. If the child is alive, startup fails, the lock cannot
be acquired, or the retry budget is exhausted, it does not signal or clean up
any unrelated process and exits with evidence. `SIGTERM`/`SIGINT` received by
the supervisor is an explicit stop: it terminates the child and does not
restart it.

## Verification boundary

The implementation and E2E tests use direct-hosted daemon + process executor,
isolated XDG directories, loopback ports, and CPU-only jobs. tmux hosting,
systemd cgroups, GPU/NVML behavior, login-session persistence, and host reboot
remain outside the verified scope and are documented as such.
