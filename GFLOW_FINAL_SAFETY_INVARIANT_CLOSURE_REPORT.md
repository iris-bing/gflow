# gflow Final Safety Invariant Closure

Date: 2026-12-11  
Baseline: `e8e527d484b8b2c8c2ae03f4e08f27a4200d22f1`  
Scope: CPU-only F-001/F-002 closure. No real GPU, remote host, service, Mojito, or production change was used.

## Executive Summary

Both residual P0 invariants are closed in the implementation under review. F-001 now requires a complete, identity-consistent observation for every managed GPU before any slot can become allocatable. F-002 now propagates unknown daemon identity and lock state as errors and never treats them as permission to signal or unlink.

This is implementation evidence, not independent approval. A fresh independent review remains required before changing the release decision or starting GPU acceptance.

## F-001 Root Cause and Fix

The prior `complete=true` flag only described successful NVML queries. The refresh loop keyed by UUID, ignored unknown UUIDs, and never invalidated a managed slot missing from the snapshot. A stale `available=true` cache could therefore reach `get_available_gpu_slots()`.

The minimal fix carries the NVML device index with each observation and validates, before applying occupancy, that every managed UUID appears exactly once with the expected index. Missing, duplicate, or changed identities block all new GPU scheduling. Unknown extra devices are ignored and do not authorize managed slots. Process-query errors now also set `available=false`, including for shared reservations; existing running job state is not changed.

Tests cover stale-cache allocation, missing UUID, UUID replacement, incomplete discovery, process-query failure, and recovery after a valid observation. No allocation algorithm or registry was added.

## F-002 Root Cause and Fix

The prior lifecycle API returned `bool` for identity verification. Missing/malformed identity, process-query uncertainty, and confirmed mismatch all became `false`; `gflowd down` interpreted that value as a stale lock and removed the lock file.

The minimal fix uses `Result<bool>`: `Ok(true)` is a verified match, `Ok(false)` is a confirmed mismatch/non-live process, and `Err` is unknown/error. Held locks with unavailable or mismatched identity now fail closed. Lock cleanup holds a successful probe FD across unlink, preventing a replacement instance from acquiring the old inode between check and removal. Stop, restart, supervisor signal, adoption, and direct startup callers propagate errors.

## RED / GREEN Evidence

| Invariant | RED evidence | GREEN evidence | Caller coverage |
|---|---|---|---|
| Missing GPU UUID | `complete_observation_missing_managed_uuid_invalidates_cached_slot` failed before fix with `[0]` available | PASS after `ac4dc53` | refresh → scheduler allocation |
| Replaced GPU UUID | old UUID was ignored and remained available | `replaced_gpu_uuid_never_authorizes_old_managed_slot` PASS | refresh → scheduler allocation |
| GPU index mismatch / duplicate | prior contract had no index validation | index is carried and validated; code review plus fake inventory | refresh identity gate |
| Unknown extra GPU | prior loop ignored extras without positive managed coverage | extras do not satisfy managed UUID set; valid managed observations remain usable | refresh identity gate |
| Process query error | previous shared branch could leave `available=true` | incomplete and explicit error paths block allocation | refresh → allocation |
| Running reservation | no terminal transition is performed by refresh | running job sets remain read-only; targeted scheduler tests pass | refresh / scheduling |
| Observation recovery | existing incomplete-observation recovery test | PASS: valid observation restores availability | refresh → queue |
| Identity read error | prior `Option` collapsed read/parse failure | `read_identity_at` returns error; held malformed lock remains | direct PID / signal callers |
| Malformed identity | prior `None` could be treated as stale | `malformed_identity_is_unknown_not_a_stale_match` PASS | down / restart / adoption |
| Identity mismatch / PID reuse | prior bool allowed stale cleanup in `down` | mismatch returns refusal; no unlink or signal | down / restart / supervisor |
| Confirmed stale lock | lock probe shows unheld | `stale_lock_cleanup_holds_probe_until_unlink` PASS | direct PID cleanup |
| Lock I/O error | prior regression already exposed false-unlocked risk | `lock_query_error_is_not_treated_as_unlocked` PASS | all lock probes return `Result` |
| Stop / restart / adoption | prior caller set was boolean-based | all lifecycle/supervisor callers use checked result; E2E regression PASS | down, restart, supervisor, up |

## Complete Contracts and Caller Audit

GPU allocation is authorized only after: NVML observation is complete; managed UUID coverage is exact; UUID-to-index identity matches; process queries succeed; and occupancy is compatible with the requested sharing mode. Running reservations are preserved as state, but an unknown process query cannot authorize a new shared allocation.

Daemon destructive actions require: lock ownership probe succeeds; identity file is readable and valid; PID, process group, and start time match immediately before a signal; and lock unlink is performed only through a verified unheld probe. Unknown identity or lock ownership propagates as an error. Callers audited: `down`, `restart`, `up`, supervisor stop/restart, supervisor adoption, adopted-daemon liveness, direct PID lookup, and stale-lock cleanup.

## Full Serial Regression

- `cargo fmt --all --check`: PASS
- `cargo test --locked --all-features --workspace -- --test-threads=1`: PASS — 423 unit tests, 32 daemon E2E tests, 17 integration tests, 18 doctests; 3 doctests ignored.
- `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`: PASS
- `git diff --check`: PASS
- `git diff --check v0.4.19-research.0..HEAD`: PASS
- No GPU test was run or authorized.

The first in-sandbox attempt was blocked only by local mock-port permissions (41 wiremock/webhook tests); the same suite was rerun through the approved external execution path and passed completely.

## Remaining Risks and Decision

No new source-level P0 was found in the audited F-001/F-002 call chains. GPU acceptance remains required separately because this task intentionally used fake observations only. Formal independent re-review is recommended. This report does not authorize GPU testing, merge, release, deployment, or Mojito integration.

## Commits

1. `ac4dc53` — F-001 GPU identity coverage fix and tests.
2. `351cdad` — F-002 daemon identity/lock fail-closed fix and tests.
3. Report/checklist/tracker commit: the final documentation commit reported with the delivery.
