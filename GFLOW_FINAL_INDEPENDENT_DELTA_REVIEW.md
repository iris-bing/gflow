# Final Independent Delta Review

Date: 2026-12-11
Reviewer role: independent release reviewer
Candidate: `642bbd0a9964ac20e04c6ed4f149b00f1d763f3c`
Baseline: `v0.4.19-research.0` / `e3a5e2757e5d1f83a54203c1756d4aea2f5397a4`
Previous review HEAD: `eec2365bc0e29c53c48e082f63c8eb015a053536`

## Executive summary

Decision: **NO-GO**.

The authorized candidate is synchronized to the remote branch and the
independent CPU regression is green. The original F-001/F-002 fixes address
the reproduced baseline failures, but two residual P0 safety boundaries remain
unclosed in the reviewed source:

1. A complete NVML refresh whose UUID set no longer matches cached scheduler
   slots leaves unmatched old slots unchanged. A previously available slot can
   therefore remain allocatable without a current identity observation.
2. `verify_before_signal()` returns only `bool`; `gflowd down` removes the lock
   file when that check is false. An identity read/verification error is thus
   not distinguishable from a stale identity mismatch at this destructive
   cleanup point.

These are source-review findings, not failures of the new targeted tests. No
real GPU, remote host, production service, Mojito, or release operation was
used in this review.

## Candidate and synchronization

- Origin: `https://github.com/iris-bing/gflow.git`.
- Branch: `fix/r01-job-lifecycle-reconciliation`.
- Local HEAD: `642bbd0a9964ac20e04c6ed4f149b00f1d763f3c`.
- Remote HEAD: `642bbd0a9964ac20e04c6ed4f149b00f1d763f3c`.
- PR #1: OPEN, Draft, base `develop`, head matches candidate, merge state
  `CLEAN`; no recorded reviews or GitHub checks.
- Working tree: only untracked private B1/B2 reports; neither was staged or
  uploaded.
- Reviewed delta: exactly commits `1f615d5`, `c5cf6fe`, `22ecbf7`, and
  `642bbd0`.

## F-001 — NVML discovery fail-closed

### Verified

`src/multicall/gflowd/scheduler_runtime/gpu.rs:6-115` introduces an explicit
snapshot completeness bit. Device-count, device-index, UUID, and process-query
failures set `complete=false`; `refresh_gpu_slots()` then marks every managed
slot unavailable with `nvml_observation_incomplete` before
`prepare_jobs_for_execution()` is reached. This protects the actual allocation
entry point in `src/multicall/gflowd/scheduler_runtime/event_loop.rs:214-216`.

The targeted test
`incomplete_nvml_observation_never_schedules_from_stale_available_cache`
passed for all four injected failure classes and then verified recovery after a
complete observation. The baseline RED evidence is preserved in the original
remediation report.

### Residual P0 finding

The complete path iterates observations and skips unknown UUIDs at
`gpu.rs:146-149`, but it never marks cached slots that were absent from the
current observation unavailable. Therefore a stale slot UUID can retain its
previous `available=true` value when NVML returns a different or incomplete
identity set without an API error. The scheduler allocation code consumes
cached availability directly in `src/core/scheduler/access.rs:190-205`.

The new test uses the same `test-gpu` UUID for its recovery fixture and does not
cover an unknown/missing UUID against an existing available slot.

**Verdict: PARTIALLY CLOSED. Release blocker: YES.**

Minimal next action: make the refresh contract compare the current observed
UUID/index set with all managed slots and mark every unmatched slot unavailable
until a complete identity-consistent snapshot is observed; add a direct
allocation test for that case. Preserve running jobs and reservations.

## F-002 — daemon lock-query errors

### Verified

`src/multicall/gflowd/commands/lifecycle.rs:139-153` now propagates lock probe
errors as `Result<bool>`. `direct_daemon_pid()` at lines 248-261 cleans a lock
file only after a confirmed unheld lock. Supervisor startup/adoption and direct
restart paths propagate `daemon_lock_held()?` and refuse unknown lock state.

The targeted test
`lock_query_error_is_not_treated_as_unlocked` passed. Existing lifecycle and
supervisor tests also passed, including stale-lock, PID identity, duplicate
supervisor, adoption, restart, stop, and recovery cases.

### Residual P0 finding

`verify_before_signal()` at `lifecycle.rs:216-227` collapses process liveness,
identity-file read failure, identity mismatch, and process identity mismatch
into `false`. In `src/multicall/gflowd/commands/down.rs:22-29`, a false result
causes `remove_daemon_lock()` before reporting a stale lock. If the daemon is
still live but the identity cannot be read or verified, this is destructive
cleanup while ownership is unknown. The new injected test covers the lock probe
error helper, not this identity-read/cleanup path.

**Verdict: PARTIALLY CLOSED. Release blocker: YES.**

Minimal next action: preserve an explicit error/unknown result through
`verify_before_signal()` and make `down` refuse lock removal on unknown state;
retain cleanup only for a positively confirmed unheld/stale lock. Add direct
tests for identity-read failure, held-lock cleanup refusal, and stop behavior.

## F-003 — cumulative documentation diff

`git diff --check v0.4.19-research.0..HEAD` passed. Historical NO-GO and
failure evidence remain present. The private B1/B2 reports remain untracked.

**Verdict: CLOSED. Release blocker: NO.**

## Independent regression

Fresh commands on candidate `642bbd0a9964ac20e04c6ed4f149b00f1d763f3c`:

- Targeted F-001 test: PASS.
- Targeted F-002 test: PASS.
- `cargo fmt --all --check`: PASS.
- `cargo test --locked --all-features --workspace -- --test-threads=1`:
  418 unit, 32 daemon E2E, 17 integration, and 18 doctests passed; 3 doctests
  ignored; 0 failures.
- `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`:
  PASS.
- `git diff --check`: PASS.
- `git diff --check v0.4.19-research.0..HEAD`: PASS.

## Privacy and scope

The reviewed four-commit delta contains no credentials, private GPU UUIDs,
private research data, or raw private logs. No production source was changed
during this review. No GPU experiment was run.

## Minimal GPU regression requirement

No GPU regression was executed, as required. Before any GPU release decision,
run only a minimal local GPU regression after the two residual P0 fixes are
independently reviewed: one CUDA smoke job, one short queued-job progression
pair, one external-occupancy protection check, and daemon crash/recovery with
final cleanup. Estimated budget: 2–3 GPU-minutes on an authorized GPU. Do not
repeat full Stage B. Remote rerun is not justified by this delta alone.

## Supported scope and release decision

The evidence continues to support only supervised CPU/process-executor use and
the previously documented bounded historical GPU scope. It does not establish
unattended research, native tmux recovery, logout/linger/boot/reboot
persistence, power-loss durability, unified multi-host scheduling, or
system-level GPU isolation.

**Final decision: NO-GO.**

Do not merge, mark the PR ready, release, deploy, run GPU experiments, or begin
Mojito integration until F-001 and F-002 residual P0 paths are minimally fixed
and independently re-reviewed.

## Required next actions

1. Fix and test the unmatched GPU identity fail-closed path.
2. Fix and test identity-read/verification uncertainty before lock cleanup.
3. Request a new independent delta review.
4. Only after that review, decide whether the minimal GPU regression is needed
   and whether PR #1 can leave Draft.
