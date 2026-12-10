# R01 — Job Lifecycle Reconciliation Report

Date: 2026-12-10  
Branch: `fix/r01-job-lifecycle-reconciliation`

## Scope

R01 addresses a scheduler-state race in which a queued GPU job could stop
progressing after the previous exclusive job failed or exited between GPU
monitor polls. This is CPU/unit-testable scheduler logic. No new GPU test
budget was used and no real GPU was accessed in this phase.

## Reproduction and classification

The prior local report recorded a real job whose callback did not settle after
daemon restart. That evidence is retained as R02/R03 recovery evidence, not
reused as proof of an R01 bug.

The R01 reproduction is the upstream minimal scenario: submit a high-priority
exclusive job and a queued job, start the first, fail it before the next GPU
poll, then trigger the completion scheduling pass. On the 0.4.19 source, the
pass reads the cached busy slot; the GPU monitor can compare two free samples
and publish no availability event. The second job therefore waits for an
unrelated scheduler event.

## Root cause

In `src/multicall/gflowd/scheduler_runtime/event_loop.rs`, 0.4.19 refreshed
GPU slots after allocating jobs, but not before every scheduling decision.
`src/multicall/gflowd/scheduler_runtime/monitors.rs` compared monitor output to
its own previous sample rather than the cached state used by scheduling. This
allowed a short busy interval to be missed.

## Fix

The R01 branch reuses two official upstream fixes:

- `092c2cd` derives from upstream `68c5ad2`: refresh GPU observations before a
  scheduling pass, separate NVML observations for testability, and add the
  minimal failing-between-polls regression.
- `a7e71f0` derives from upstream `4106e49`: carry released-GPU information
  through completion scheduling, wake queued jobs when availability changes,
  and add lingering-process/unignore regression coverage.

The commits were adapted only for the 0.4.19 baseline's context conflicts.
No second scheduler, queue, resource manager, or Mojito integration was
introduced.

## Validation

- Upstream-derived unit tests are present for the race and related wake paths.
- The local environment has no Rust toolchain (`cargo`/`rustc` unavailable),
  so no local test result is claimed.
- Fork CI is the required validation path before acceptance; its result must be
  recorded here before merging or tagging a research release.
- No real GPU test is required for this scheduler-state fix.

## Review and rollback

The patch is limited to scheduler GPU observation/event handling and its tests.
Rollback is `git revert a7e71f0 092c2cd` on the R01 branch, or reset a private
test checkout to `v0.4.19-research.0`; no force-push is required.

Independent review: pending in this phase; a separate second-pass source review
is required before R01 is frozen.

## Acceptance

**PENDING CI AND REVIEW.** R01 is not yet a production-readiness decision and
does not promote R02–R05. Mojito integration and formal production deployment
remain out of scope.

