# GFlow Stage A — Production Environment Validation

Date: 2026-12-10/11<br>
Repository: `fix/r01-job-lifecycle-reconciliation`<br>
Binary: gflow 0.4.19 workspace build<br>
Scope: CPU-only local validation; no GPU, psu-ist, Mojito, sudo, linger, reboot, or formal service installation.

## Executive result

**STAGE A CONDITIONAL ACCEPTANCE — supervised CPU operation only.**

The real host user manager is usable outside the Codex sandbox. An isolated
linked user unit hosted `gflowd supervise`, survived a controlled supervisor
failure, and systemd restarted the service. The service-hosted baseline job
completed normally. However, systemd's default service cgroup cleanup also
terminated the daemon/runner when the supervisor was killed; the in-flight job
failed safely rather than being transparently recovered. A completed-before-
recovery job was also observed as `Failed` after the daemon crash because its
durable result had already been cleaned while persisted state still said
`Running`. Therefore Level 0 recovery and unattended research are not accepted.

## Environment preflight

| Check | Result | Evidence |
|---|---|---|
| Default Codex execution | BLOCKED for user-manager control | `systemctl --user ...` returned `Operation not permitted`; sandbox PID 1 was `codex-linux-sandbox` |
| Approved external execution | PASS | host user manager `systemd 255.4-1ubuntu8.18`, `is-system-running=running` |
| Identity | PASS | user `shuaibing`, uid 1000; host groups intact |
| Runtime bus/socket | PASS externally | `/run/user/1000/bus` and user-manager socket present |
| Linger | NOT ENABLED | `loginctl`: `Linger=no`; no change made |
| Unit syntax | PASS | `systemd-analyze verify` returned 0 for isolated unit |
| GPU/remote access | NOT TESTED BY DESIGN | Stage A authorization is CPU-only |

## Isolated service and timeline

The temporary unit was `gflow-stage-a.service`, on loopback port `39671`, with
isolated XDG config/data/runtime directories. It was linked from `/tmp` only,
never enabled as a formal production service, and removed during cleanup.

| Time/event | Evidence |
|---|---|
| Initial service start | supervisor PID `570717`, daemon PID `570728`, service active |
| Daemon SIGKILL | controlled exact child termination; supervisor recorded `recovery_attempt` |
| Inner supervisor recovery | daemon replacement PID `572317`; health returned `{"status":"ok"}` |
| Job 10 | payload exited 0 and wrote output once; after recovery scheduler marked it Failed due missing runner/result |
| Outer systemd restart | `NRestarts=0` → `1` (then `2` after second controlled test), new service/daemon PIDs, health active |
| Job 11 | submitted before killing verified service supervisor; final state Failed; no duplicate submission |
| Job 12 control | normal service-hosted script completed `Finished (CD)`; output present once |
| Cleanup | temporary unit stopped/unlinked; port 39671 unreachable; no test process remained |

## Source review and minimal fix

The review found a real race in `src/multicall/gflowd/supervisor.rs`: a stop
request or supervisor signal arriving during `restart-delay-secs` was not
observed until after a replacement daemon was spawned. The implementation now
uses `tokio::select!` for termination signals and checks the stop request and
daemon lock again immediately before spawning. `request_stop` now propagates a
failed `kill(2)` instead of silently succeeding. The supervisor lock checks in
`commands/down.rs` and `commands/restart.rs` no longer use `unwrap_or(false)`;
lock-query errors fail closed.

No scheduler, GPU resource manager, cross-host coordinator, Mojito code, or
driver/CUDA configuration was changed.

## Regression matrix

| Capability | Result | Evidence |
|---|---|---|
| User-manager runtime outside sandbox | PASS | real host `systemctl --user` |
| Unit syntax and cgroup placement | PASS | systemd verify; supervisor/daemon/runner shared service cgroup |
| Normal CPU service job | PASS | Job 12, Finished, exit 0 |
| Daemon crash inner replacement | PASS | PID 570728 → 572317; health restored |
| Stop during recovery delay | PASS after fix | new E2E; no replacement daemon |
| Existing supervisor regressions | PASS | 7 targeted supervisor E2Es |
| Duplicate supervisor protection | PASS | existing E2E |
| Bounded crash-loop protection | PASS | existing E2E |
| Outer systemd supervisor restart | PASS | service active, `NRestarts=2` |
| In-flight job Level 0 recovery | FAIL | Job 11 failed when systemd cleaned service cgroup |
| Completed-before-recovery reconciliation | FAIL | Job 10 exit 0/output once, then recovery marked Failed |
| SSH disconnect | NOT TESTED | no SSH/session disruption performed |
| Last logout with linger | NOT TESTED | linger remains disabled |
| Boot/reboot identity recovery | NOT TESTED | shared host reboot prohibited |
| 15–20 minute soak | NOT TESTED | not justified after recovery failure |
| Real GPU/CUDA | NOT TESTED | outside Stage A scope |

## Before / after

| Capability | Before R05/Stage A | Stage A result |
|---|---|---|
| Daemon persistence | Conditional | Conditional within active user-manager scope |
| Normal restart | Level 1 | Level 1 retained; direct supervisor path tested |
| Unexpected failure | Level 2 | Service restarts safely; Level 0 not achieved |
| Stop-delay race | Unverified | Fixed and regression-tested |
| Automatic recovery | Not accepted | Safe bounded service restart, but not transparent job recovery |
| Manual stale/unknown handling | Required | Still required for uncertain jobs |
| GPU safety | Previously PASS | Not exercised in Stage A; unchanged by code |
| Unattended research | Restricted | **NO-GO** |

## Operational decision

Recommended use is supervised CPU development/testing with one explicit config,
one user-level service only after verifying cgroup behavior, and operator review
of every job that was Running during daemon/service failure. Do not enable
linger, install a formal service, or run production research from this result.

**Mojito V5.0:** no new integration condition is granted. A Level 0 or an
explicitly reviewed safe automatic recovery design is still required.

## Remaining minimum work

1. Reconcile a completed runner result with persisted Running state atomically
   across daemon loss, without guessing or resubmitting.
2. Decide and test an explicitly safe service cgroup policy for supervisor
   failure; preserving runners must not create duplicate daemons or orphaned
   resources.
3. Separately authorize and validate SSH/logout/boot behavior before any
   unattended claim.
