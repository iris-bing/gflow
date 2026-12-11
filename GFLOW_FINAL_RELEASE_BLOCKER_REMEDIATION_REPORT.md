# Final Release Blocker Remediation Report

Date: 2026-12-11<br>
Repository: `https://github.com/iris-bing/gflow.git`<br>
Branch: `fix/r01-job-lifecycle-reconciliation`<br>
Baseline: `v0.4.19-research.0` / `e3a5e2757e5d1f83a54203c1756d4aea2f5397a4`

## Executive summary

The two P0 findings from the independent review were reproduced on the tagged
baseline and remediated with minimal CPU-only changes. The implementation is
**RELEASE BLOCKERS REMEDIATED — READY FOR INDEPENDENT RE-REVIEW**. This is not
final release approval, GPU approval, autonomous-research approval, or a change
to the original independent review's NO-GO record.

No real GPU, remote host, formal service, Mojito, or production daemon was used.

## F-001 — incomplete NVML discovery

Root cause: device-count failure returned no snapshot and device-index/UUID
failures skipped devices, leaving cached `available=true` usable by the next
scheduling pass. Process-query errors were conservative for one slot but were
not represented as a complete observation.

Fix: `GpuObservationSnapshot` carries an explicit completeness bit. Any
incomplete device count, device lookup, UUID lookup, or process query marks all
managed slots unavailable with `nvml_observation_incomplete`; existing jobs,
reservations, and runner state are not cleared. A complete later observation
restores normal availability and queue progression without daemon restart.

RED: on baseline `v0.4.19-research.0`, the stale-cache scheduling fixture
failed at `DeviceCount must not schedule from stale availability`, exercising
the actual `refresh_gpu_slots` and `prepare_jobs_for_execution` path.

GREEN: `incomplete_nvml_observation_never_schedules_from_stale_available_cache`
passes for DeviceCount, DeviceLookup, UUID lookup, and ProcessQuery failures;
each schedules zero queued jobs, and a valid empty observation restores
availability. The existing R01 queue-progression test passes.

## F-002 — lock-query errors treated as unlocked

Root cause: `lock_held_at` and `daemon_lock_held` converted all path/open/flock
errors into `false`; direct PID lookup could clean up the lock and startup or
replacement could proceed while ownership was unknown.

Fix: lock state now propagates as `Result<bool>`. `direct_daemon_pid` propagates
the error and performs stale-file cleanup only after a confirmed unheld lock.
Startup, adoption, replacement, stop, restart, status, reload, and duplicate
instance paths use `?`; unknown state is never treated as unlocked.

RED: in an isolated temporary baseline worktree,
`lock_query_error_must_not_be_treated_as_unlocked` failed because the baseline
returned `false` for `/dev/null/gflowd.lock` query failure.

GREEN: `lock_query_error_is_not_treated_as_unlocked` passes with a deterministic
injected probe error; existing held/unheld, stale-lock, PID identity,
supervisor, restart, stop, and adoption tests pass.

## F-003 — cumulative documentation diff check

Historical Markdown whitespace was normalized while preserving intentional line
breaks as `<br>`, and extra blank EOF lines were removed. The cumulative
`git diff --check v0.4.19-research.0..HEAD` is clean. Historical conclusions
were not changed and private B1/B2 reports remain untracked.

## Acceptance matrix

| Finding / capability | Result | Evidence |
|---|---|---|
| F-001 baseline RED | FIXED AND PASS | Baseline stale-cache test failed |
| F-001 device count/index/UUID/process failures | FIXED AND PASS | Failure fixture matrix |
| F-001 running/reservation safety | PASS | Failure path only changes availability/reason |
| F-001 observation recovery and R01-Q | FIXED AND PASS | Recovery assertion and existing queue test |
| F-002 baseline RED | FIXED AND PASS | Baseline isolated lock-error test failed |
| F-002 lock propagation and lifecycle callers | FIXED AND PASS | Injected error test plus call-site audit |
| F-002 duplicate instance/PID safety | PASS | Existing lifecycle/supervisor tests |
| F-003 cumulative diff check | FIXED AND PASS | `git diff --check` clean |
| Complete serial regression | PASS | 418 unit, 32 daemon E2E, 17 integration, 18 doctests passed, 3 ignored |
| Clippy | PASS | Locked all-features workspace, `-D warnings` |
| Formatting | PASS | `cargo fmt --all --check` |
| Privacy and scope | PASS | No GPU, remote, private reports, Mojito, or production service changes |
| Test cleanup | PASS | Temporary isolated resources only |

## Commits and limitations

- F-001: `1f615d5` — `fix: fail closed on incomplete NVML GPU observations`.
- F-002: `c5cf6fe` plus lint-only cleanup in `22ecbf7` —
  `fix: propagate daemon lock query failures safely`.
- F-003 and remediation documentation: `22ecbf7` —
  `docs: normalize cumulative report formatting`.
- Final candidate: `22ecbf7`.

The cumulative diff contains no new scheduler, queue, lock database, automatic
resubmission, or GPU manager. Unknown GPU observations block allocation and do
not clear reservations; unknown lock state blocks lifecycle actions and does
not remove lock files.

Native tmux recovery, logout/linger/boot/reboot/power-loss durability, system
GPU isolation, unified multi-host scheduling, real GPU regression for these new
paths, and unattended research remain unverified or out of scope. The original
independent review NO-GO remains unchanged.

## Decision

**READY FOR INDEPENDENT RE-REVIEW.** A fresh independent review is required
before changing PR state, merging, releasing, deploying, integrating Mojito,
or declaring autonomous research readiness. No new GPU budget was consumed.
