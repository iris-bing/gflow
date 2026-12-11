# gflow R05 Production Daemon Persistence Report

Date: 2026-12-10
Branch: `fix/r01-job-lifecycle-reconciliation`
Baseline: `54dc496f54319962f94c715809bbe90689af5ec4`
Scope: CPU-only, user-level hosting configuration and direct/process recovery

## 1. Executive summary

**R05 PARTIALLY RESOLVED.** The service generator now hosts the existing R04
`gflowd supervise` command, preserves daemon overrides, uses explicit stop
routing, and bounds outer systemd restart attempts. Static generation tests and
the complete targeted R04 supervisor regression passed.

The current execution environment exposes a systemd user socket but denies
user-manager access: both `systemctl --user` and `loginctl` returned
`Operation not permitted`. No systemd unit was installed or started, and
terminal/SSH/logout/cgroup persistence is not claimed as runtime PASS. No
linger, system service, reboot, GPU, CUDA, Mojito, or formal production service
was changed.

## 2. Environment investigation

| Check | Result |
|---|---|
| systemd | 255.4-1ubuntu8.18 present |
| XDG runtime socket | `/run/user/1000/systemd/private` present |
| `systemctl --user` | BLOCKED: `Operation not permitted` |
| `loginctl` user query | BLOCKED: `Operation not permitted` |
| linger change | Not performed; prohibited |
| tmux | Not selected or started in R05 |
| permissions | ordinary user; no sudo used |

Historical evidence was inherited: previous shared-host observations recorded
`Linger=no` and a degraded remote user manager. No remote reconnection or new
GPU authorization was used in this CPU-only task.

## 3. Hosting decision

The selected hosting mode is the existing optional systemd user unit, adapted
to run `gflowd supervise`. It is the smallest mature user-level mechanism and
keeps service hosting separate from R04 daemon recovery. tmux remains a
fallback convenience only, not a production persistence claim. Foreground
supervise remains the only runtime mode directly exercised by this round.

The generated unit contains `Restart=on-failure`, `RestartSec=2`,
`StartLimitIntervalSec=60`, `StartLimitBurst=3`, `TimeoutStopSec=30`, and an
`ExecStop` invoking `gflowd stop`. A service-level restart is documented as
potentially destructive; lossless maintenance remains `gflowd restart`.

## 4. Minimal implementation

- Added supervisor-specific unit command generation with config, GPU list,
  allocation strategy, and poll interval forwarding.
- Changed generated `ExecStart` from direct daemon to `gflowd supervise`.
- Added explicit `ExecStop` and bounded systemd start-rate policy.
- Added no scheduler state, queue, GPU manager, watchdog framework, or job
  resubmission path.
- Added operations and final acceptance planning documentation.

No core R04 recovery algorithm was changed.

## 5. R04 directed regression evidence

The targeted suite was first attempted in the default sandbox and all six tests
were blocked before assertions by `Operation not permitted` during test fixture
setup. The same existing test command was then run under the approved
sandbox-external execution mechanism.

| Test group | Result |
|---|---:|
| supervisor recovery/stop/restart/crash-loop E2E | 6 passed, 0 failed |
| systemd unit generation tests | 5 passed, 0 failed |

The six E2E tests covered running-job plus pending-queue recovery, offline
success/failure adoption, duplicate supervisor rejection, explicit stop,
normal restart compatibility, and bounded crash-loop termination.

## 6. Persistence and lifecycle matrix

| Capability | Before R05 | After R05 | Evidence |
|---|---|---|---|
| Terminal independence | Foreground only | Configuration prepared; runtime not verified | user manager blocked |
| SSH disconnect independence | Historical/limited | NOT TESTED in R05 | no SSH run |
| Last logout independence | Unverified; linger not enabled | NOT TESTED | no linger change |
| Supervisor failure recovery | R04 foreground only | Safe bounded service policy prepared; handoff unverified | no user-manager access |
| Daemon automatic recovery | PASS direct/process CPU-only | PASS retained | 6 R04 E2Es |
| Normal maintenance restart | PASS direct/process CPU-only | PASS retained | targeted E2E |
| Explicit stop | PASS | PASS retained | targeted E2E + ExecStop wiring |
| Crash-loop protection | PASS in R04 supervisor | PASS retained; outer rate limit added | crash-loop E2E + unit test |
| Persistent state | PASS for durable runner paths | PASS for existing paths; service lifecycle unverified | R03/R04 evidence |
| Persistent logs | PASS for recovery JSONL path | PASS path retained; systemd journal not tested | source + report |
| Host reboot reconciliation | NOT TESTED | NOT TESTED | reboot prohibited |
| Boot startup | Unverified | Unverified; unit declares `WantedBy=default.target` | no manager access |
| Real GPU persistence | Not tested in R04 | NOT TESTED | reserved for final acceptance |

## 7. cgroup and process lifecycle

The intended process hierarchy is systemd user service → `gflowd supervise` →
direct `gflowd` → durable runner/payload. The runner's `setsid()` does not prove
cgroup independence. Because the user manager could not be controlled, cgroup
membership and service-stop behavior were not measured. Service-level stop or
restart must therefore be treated as destructive to running jobs until a
permitted user-manager test confirms otherwise. The already-verified
`gflowd restart` handoff remains the supported maintenance path.

## 8. R04 race and safety findings

The existing directed supervisor suite passed without a source change:

- explicit stop is terminal and does not restart the daemon;
- normal restart preserves the R02 handoff path;
- duplicate supervisor startup is rejected by the supervisor lock;
- crash-loop recovery stops at the configured finite budget;
- the supervisor never resubmits uncertain jobs.

Stop-during-recovery-delay, supervisor-signal-during-delay, and concurrent
stop/restart were not separately injected in this round; no claim is made for
those unexecuted permutations. No new race was reproduced.

## 9. Host reboot policy

R05 does not reboot a host. A host reboot terminates OS processes; it cannot
resume an uncheckpointed payload. On restart, only durable completion results
may be trusted. Running/unknown jobs must remain recovery-required and must not
be automatically resubmitted. Boot identity reconciliation remains a final
acceptance item.

## 10. Soak and GPU scope

The authorized R05 scope is CPU-only. A new 15–30 minute service-hosted soak
was not run because the required user manager was inaccessible. No real GPU,
NVML, driver, CUDA, or remote host process was touched.

## 11. Verification and review

Fresh verification completed so far:

- focused unit tests: 5 passed;
- targeted supervisor E2E: 6 passed;
- no systemd service was installed;
- no test service, daemon, runner, or tmux session remained after the E2E run.

Independent reviewer agent was unavailable; this is self-review. Full format,
workspace test, clippy, diff audit, commit, and push remain delivery gates.

## 12. Remaining limitations

- user-manager runtime access is blocked by the execution environment;
- systemd cgroup behavior and supervisor-failure handoff are unverified;
- SSH disconnect, last logout, boot startup, and reboot reconciliation remain
  unverified;
- real GPU persistence remains reserved for final production acceptance;
- native tmux executor recovery remains outside this R05 configuration change.

## 13. Acceptance decision

**R05 PARTIALLY RESOLVED — CONFIGURATION ADAPTED, USER-MANAGER RUNTIME NOT
VERIFIED.** The generated service is ready for separately authorized
user-manager validation, but this round does not support an autonomous
research-use or production-readiness claim.

Rollback is the revert of the R05 implementation and documentation commits;
existing R01–R04 commits and durable state/log directories remain intact.

## 14. Stage A follow-up

The later Stage A validation used the approved external execution path and
confirmed that the host user manager is operational outside the Codex sandbox.
It also tested an isolated linked user unit and found that systemd's default
service cgroup cleanup terminates the daemon and runner when the supervisor is
killed. Job recovery therefore remains conditional: service restart is safe,
but transparent Level 0 recovery is not established. See
`GFLOW_STAGE_A_PRODUCTION_ENVIRONMENT_VALIDATION_REPORT.md` for the complete
timeline, Job IDs, source fix, and matrix.
