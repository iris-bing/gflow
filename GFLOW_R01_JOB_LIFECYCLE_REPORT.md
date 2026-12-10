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

The R01 branch retains the focused part of official upstream `68c5ad2`:
refresh GPU observations before a scheduling pass, separate NVML observations
for testability, and add the failing-between-polls regression. The later
upstream `4106e49` follow-up was not retained because its context would import
unrelated post-0.4.19 behavior.

The change was adapted only for the 0.4.19 baseline; unrelated off-hours
changes were removed. No second scheduler, queue, resource manager, or Mojito
integration was introduced.

## Validation

- An upstream-derived unit test is present for the failing-between-polls race.
- A user-level Rust stable toolchain was installed without `sudo` or system
  changes. `cargo fmt --all --check` passed.
- `cargo test --offline --locked --all-features --workspace` could not start
  because the local cache lacks `anyhow`; the online retry could not resolve
  `index.crates.io`. No test pass is claimed.
- Draft PR: https://github.com/iris-bing/gflow/pull/1. The fork reports no
  Actions checks for this PR, so GitHub CI also cannot currently serve as a
  substitute test result. The PR remains draft.
- No real GPU test is required for this scheduler-state fix.

## Review and rollback

The patch is limited to scheduler GPU observation/event handling and its tests.
Rollback is to `v0.4.19-research.0` in a private test checkout, or by reverting
the R01 source commit after it is identified in the final branch history; no
force-push is required.

Independent review: pending in this phase; a separate second-pass source review
is required before R01 is frozen.

## Acceptance

**PENDING TEST EXECUTION AND REVIEW.** The source fix and formatting check are
complete, but the regression suite remains unexecuted because dependencies are
unavailable and the Fork exposes no PR checks. R01 is not yet accepted and is
not a production-readiness decision; it does not promote R02–R05. Mojito
integration and formal production deployment remain out of scope.
