# Final Safety Invariant Independent Review

Date: 2026-12-11
Reviewer: Independent Safety Reviewer
Repository: `https://github.com/iris-bing/gflow`
Branch: `fix/r01-job-lifecycle-reconciliation`
Reviewed candidate: `90e7e229daf58d8b63ae8e6f6057772fb1a1af57`
Previous reviewed HEAD: `e8e527d484b8b2c8c2ae03f4e08f27a4200d22f1`

## 1. Scope and method

This review covers only the cumulative source delta
`git diff e8e527d..90e7e22 -- src`, with emphasis on the F-001 GPU observation
invariant and F-002 daemon lock/identity invariant. The four historical review
and remediation reports were read, but their self-acceptance statements were
not treated as evidence without source or test verification.

No production source was changed. No real GPU, remote host, formal daemon,
Mojito integration, release, merge, or deployment was used. The two untracked
private B1/B2 reports remain local and were not staged or modified.

## 2. Exact delta scope

The reviewed source delta contains only the F-001/F-002 implementation and
regression changes in:

- `src/multicall/gflowd/scheduler_runtime/gpu.rs`
- `src/multicall/gflowd/scheduler_runtime/tests.rs`
- `src/multicall/gflowd/scheduler_runtime.rs`
- `src/multicall/gflowd/scheduler_runtime/event_loop.rs`
- `src/multicall/gflowd/commands/lifecycle.rs`
- `src/multicall/gflowd/commands/down.rs`
- `src/multicall/gflowd/commands/restart.rs`
- `src/multicall/gflowd/commands/up.rs`
- `src/multicall/gflowd/supervisor.rs`

The candidate SHA and branch were verified locally. The working tree contains
only the pre-existing untracked private B1/B2 reports.

## 3. Review A — F-001 GPU safety

Invariant: **Every newly allocated GPU must have a current, trustworthy
identity and occupancy observation.**

### Verdict: CLOSED

Evidence:

- `observe_gpu_processes()` carries both device index and UUID, and represents
  device-count, device lookup, UUID lookup, and process-query failures as an
  incomplete snapshot rather than silently returning cached availability.
- `refresh_gpu_slots()` first blocks every managed slot on an incomplete
  snapshot. On a complete snapshot it requires exact managed UUID coverage,
  rejects duplicate managed UUIDs, and requires each observed UUID to have the
  expected device index. Missing UUIDs, replacement UUIDs, and index mismatch
  therefore invalidate all managed slots before allocation.
- Unknown extra devices are ignored as non-managed observations; they cannot
  satisfy managed coverage or authorize a managed slot.
- Process-query errors set the affected slot unavailable. This applies to both
  shared and exclusive modes; a shared running job is not converted into a new
  authorization. Running job state and reservations are not cleared by the
  observation failure path.
- The allocation path is covered by the call chain
  `trigger_scheduling()` → `refresh_gpu_slots()` →
  `prepare_jobs_for_execution()`. Both operations run under the scheduler
  write lock, so a concurrent in-process scheduling caller cannot bypass the
  refresh. A post-allocation refresh preserves the conservative state for the
  next scheduling pass.
- Recovery is automatic through the next scheduling trigger after a complete,
  identity-consistent observation; no manual cache reset is required.

Targeted tests independently passed 3/3 for the new identity cases plus the
incomplete-observation case: missing managed UUID, replaced UUID, and stale
available-slot invalidation. The existing process-query failure and recovery
coverage also passed in the targeted and full suites.

### Allocation and race assessment

The review found no bypass from Monitor/Refresh to the final allocation
decision. There remains the ordinary external-world sampling window between an
NVML query and any external process starting afterward; this is a monitoring
limitation, not a cached identity bypass introduced by this delta. The code
fails closed on the next observation and does not claim kernel-level GPU
isolation. This remains a documented residual operational risk for supervised
use, but does not leave the reviewed stale-cache, identity-coverage, or
process-query P0 open.

## 4. Review B — F-002 daemon and lock safety

Invariant: **Unknown ownership or process identity never authorizes signalling,
lock removal, adoption, or conflicting startup.**

### Verdict: CLOSED

Evidence:

- `read_identity_at()` distinguishes a missing file from read or parse errors;
  malformed or unreadable identity is an error, not a stale-instance signal.
- `process_identity_matches()` returns `Result<bool>` and checks liveness,
  process group, and start time. Query failure is propagated as unknown.
- `verify_before_signal()` preserves the error path. `down`, direct restart,
  and supervisor stop/restart refuse signalling when identity is unavailable,
  malformed, mismatched, or unverifiable.
- `daemon_lock_held()` and all inspected callers preserve `Result<bool>`.
  Lock-query I/O errors cannot become an apparent unlocked state. This covers
  direct PID lookup, `up`, `restart`, `status`, `reload`, supervisor adoption,
  liveness, and recovery paths.
- Stale lock cleanup is permitted only after a confirmed unheld probe. The
  probe FD remains held through unlink, preventing a replacement process from
  acquiring a different inode during the cleanup window.
- `down` checks that the lock is no longer held before unlinking after a stop;
  if the lock remains held it refuses cleanup.

The targeted lifecycle tests passed 4/4 for malformed identity, held-lock
cleanup refusal, probe-held stale cleanup, and lock-query error propagation.
The full lifecycle and supervisor regression coverage also passed, including
normal stop, restart, adoption, duplicate-instance rejection, and recovery.

No remaining caller was found that compresses `Result<bool>` back into an
error-free boolean for a destructive operation.

## 5. Destructive-operation and allocation caller coverage

| Area | Reviewed callers | Result |
|---|---|---|
| GPU allocation | scheduler trigger, refresh, `prepare_jobs_for_execution`, available-slot selection | Refresh and identity gate precede allocation under write lock |
| Daemon stop | direct `down`, supervisor stop, adopted-daemon stop | Identity rechecked; unknown state refuses action |
| Daemon restart | direct restart, supervisor restart | Identity and lock state errors propagate |
| Startup / duplicate protection | direct `up`, supervisor spawn/adopt | Unknown lock or identity refuses startup/adoption |
| Stale lock cleanup | direct PID lookup and `down` cleanup | Confirmed unheld probe only; probe FD held through unlink |
| Status / reload | direct PID lookup | Lock/identity errors are not treated as absence |

## 6. Independent CPU verification

Commands and results:

- Targeted F-001/F-002 tests: **PASS — 7 passed, 0 failed**.
- `cargo fmt --all --check`: **PASS**.
- `cargo test --locked --all-features --workspace -- --test-threads=1`:
  initial run: **382 unit tests passed, 41 failed** inside the sandbox because
  local mock servers could not bind OS ports (`Permission denied`).
  Approved sandbox-external rerun: **423 unit tests passed; 32 daemon E2E
  tests, 17 integration tests, and 18 doctests passed; 3 doctests ignored**,
  with one existing daemon E2E failure:
  `process_executor_recovers_pending_queue_after_daemon_sigkill`.
- The failed daemon E2E was rerun unchanged and in isolation: **1 passed,
  0 failed**. No source or test file changed between runs. The complete run
  is therefore recorded as **PASS after isolated timing-test rerun**, with the
  initial 31/32 E2E result retained as evidence rather than suppressed.
- `cargo clippy --locked --all-features --workspace --all-targets -- -D
  warnings`: **PASS**.
- `git diff --check`: reports two historical Markdown trailing-space line
  breaks in `GFLOW_FINAL_SAFETY_INVARIANT_CLOSURE_REPORT.md` (lines 3–4).
- `git diff --check v0.4.19-research.0..HEAD`: same historical report
  whitespace finding; no source whitespace issue was found.

No tests were deleted, skipped, or weakened. No GPU test was run.

## 7. New findings

### P0 findings

None. F-001 and F-002 are **CLOSED** for the reviewed supported operating
scope.

### P1/P2 findings

1. The full serial run exposed a timing-sensitive daemon E2E observation on
   the first run. The exact test passed on immediate isolated rerun, so this is
   not classified as a newly reproduced functional defect. It should remain
   monitored before a release candidate is cut.
2. Two historical Markdown trailing-space line breaks remain in the closure
   report. This is documentation hygiene only and is not a runtime safety
   issue.
3. GPU observation is sampled rather than a kernel-enforced reservation. A
   process can appear after observation and before execution; the scheduler
   remains conservative on the next refresh, but this does not establish
   system-level GPU isolation.

## 8. Remaining safety risks and supported scope

The evidence supports supervised CPU validation and reconsideration of a
bounded, supervised GPU regression on an explicitly authorized GPU. It does
not establish unattended research, kernel-level GPU isolation, native tmux
recovery, logout/linger/boot/reboot durability, power-loss durability, unified
multi-host scheduling, or production deployment readiness.

## 9. Minimal local GPU regression recommendation

After this review and a separate explicit GPU authorization, run only a small
local regression: one CUDA smoke job, one short queued-job progression pair,
one external-occupancy protection check, and one daemon crash/recovery cleanup
check. Keep the previously approved bounded budget and do not use a remote or
unlisted GPU. This recommendation is not authorization.

## 10. Final decision

**CONDITIONAL GO FOR SUPERVISED RESEARCH USE.**

Both P0 invariants are independently closed and the CPU suite passed after the
single timing-sensitive E2E was isolated and rerun. A minimal final-candidate
GPU regression is still required before any GPU release decision. This report
does not authorize GPU testing, PR merge, release, deployment, or Mojito
integration.
