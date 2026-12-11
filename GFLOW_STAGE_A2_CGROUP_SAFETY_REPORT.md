# Stage A.2 — Service cgroup Safety

Date: 2026-12-11
Branch: `fix/r01-job-lifecycle-reconciliation`
Scope: isolated local user-systemd service, CPU-only, process executor

## Decision

**STAGE A.2 ACCEPTED — LEVEL 0 within the verified local CPU-only systemd
supervisor-crash scope.** Overall unattended research remains **NO-GO**:
GPU, remote host, logout/linger, reboot, and formal production-service scopes
were not tested in this stage.

## Root cause

Stage A Job 11 used the generated unit's default `KillMode=control-group`.
When the supervisor was killed, systemd killed every remaining process in the
unit cgroup, including the separately locked daemon, runner, and payload. The
replacement supervisor therefore had no runner to adopt. See
[systemd.kill](https://www.freedesktop.org/software/systemd/man/262/systemd.kill.html)
and [systemd.service](https://www.freedesktop.org/software/systemd/man/261/systemd.service.html).

## Baseline RED evidence

An isolated temporary user unit used `KillMode=control-group`, private
configuration/data/runtime directories, and port 39731. Supervisor PID 610960
and daemon PID 610972 were in the same service cgroup as the runners and
payloads:

`/user.slice/user-1000.slice/user@1000.service/app.slice/gflow-stage-a2-baseline.service`

After SIGKILL of the supervisor, systemd restarted it (`NRestarts=1`,
replacement PID 611209), but the original runner and payloads disappeared.
Jobs 1 and 2 became `Failed`; no duplicate submission occurred. This was a
safety failure caused by cgroup cleanup, not an unsafe duplicate-execution
failure.

## Minimal correction

The generated unit now uses `KillMode=process`. The supervisor checks the
daemon lock, reads and verifies PID/process-group/start-time identity, adopts
the exact surviving daemon, and fails closed if identity is unavailable or
inconsistent. It spawns a replacement only after the lock is released. Explicit
stop still routes through the existing stop protocol and terminates owned work.

No GPU, driver, CUDA, Mojito, linger, or formal service configuration changed.

## Patched GREEN evidence

The isolated unit was regenerated with `KillMode=process`. Supervisor PID
619052 and daemon PID 619064 were started. Two jobs were submitted:

| Job | Run name | Command | Result |
|---|---|---|---|
| 1 | `gjob-1-stage-a2-green-A` | `/usr/bin/sleep 20` | Finished |
| 2 | `gjob-2-stage-a2-green-B` | `/usr/bin/sleep 20` | Finished |

After SIGKILL of supervisor 619052, systemd started replacement supervisor
619123 (`NRestarts=1`). Daemon 619064 remained alive, both jobs remained
running, and the replacement recorded:

```json
{"attempt":0,"event":"daemon_adopted","new_pid":619064,"old_pid":null,"reason":"existing verified daemon survived supervisor replacement","supervisor_pid":619123}
```

Both original Job IDs completed once. No duplicate daemon, runner, or payload
was observed. A separate explicit-stop check submitted Job 3, stopped the
isolated unit, and confirmed the service became inactive and both exact owned
PIDs disappeared.

## Regression and safety matrix

| Capability | Result | Evidence |
|---|---|---|
| Supervisor adopts surviving daemon | PASS | New TDD test; daemon PID preserved |
| Service cgroup preserves runner on supervisor crash | PASS | Isolated systemd RED/GREEN run |
| Original Job IDs and completion | PASS | Jobs 1–2 finished after replacement |
| Duplicate daemon prevention | PASS | Lock/identity adoption and supervisor suite |
| Explicit stop remains terminal | PASS | Systemd stop check and existing E2E |
| Pending queue / daemon crash recovery | PASS | Serial daemon E2E |
| Bounded supervisor crash loop | PASS | Serial daemon E2E |
| Process executor cancel/timeout | PASS in direct/process scope | Existing regression suite |
| Systemd-specific cancel/timeout injection | NOT TESTED | Not overclaimed |
| Stage A.1 completion persistence | PASS within prior scope | Stage A.1 report and regressions |
| GPU / NVML / remote host | NOT TESTED | Outside Stage A.2 |
| Logout, linger, reboot | NOT TESTED | No policy changes permitted |
| Level 3 unsafe behavior | NOT OBSERVED | Fail-closed identity checks |

## Verification

- `cargo test --locked --test daemon_e2e_test supervisor_ -- --test-threads=1`:
  8 passed, 0 failed.
- `cargo test --locked --all-features --test daemon_e2e_test -- --test-threads=1`:
  31 passed, 0 failed.
- `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`:
  passed.
- `cargo fmt --all --check`: passed after formatting.
- `git diff --check`: passed.
- A parallel full-workspace run was not used as acceptance evidence because
  daemon E2E timing caused interruption; the required daemon target was rerun
  serially and passed 31/31.

## Limitations and recommendation

`KillMode=process` is intentionally narrow: systemd documents that it lets
children escape normal cgroup cleanup and generally discourages it. Safety here
relies on gflow's single-instance lock, process identity verification, durable
runner recovery, and explicit stop protocol. A systemctl-level explicit restart
remains intentionally terminating; this is not lossless maintenance.

Outer systemd restart limits and inner supervisor retry limits remain bounded,
but host-manager StartLimit behavior was not exhaustively fault-injected.
Unknown daemon identity, lock inconsistency, or ambiguous liveness fails closed;
there is no automatic resubmission. No Level 3 unsafe behavior was observed.

Stage B may proceed only as supervised CPU validation after review. Do not
promote this result to autonomous research, GPU deployment, formal service
installation, or Mojito integration.
