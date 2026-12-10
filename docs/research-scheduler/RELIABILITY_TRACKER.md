# Reliability Tracker

## R01 — Job Lifecycle Reconciliation

- Status: ACTIVE, fix implemented pending CI and review evidence.
- Problem: a queued GPU job could remain queued after the preceding job
  finished between GPU monitor polls.
- Root cause: the scheduling pass consumed stale GPU availability state and
  the monitor could miss the short-lived busy interval.
- Fix branch: `fix/r01-job-lifecycle-reconciliation`.
- Fix commits: `092c2cd` and `a7e71f0`, derived from upstream `68c5ad2` and
  `4106e49`.
- Test evidence: upstream-derived regression tests cover a failing exclusive
  job between polls, lingering-process release, and manual unignore wakeup.
- Acceptance: pending CI and independent review; no GPU test is required for
  this CPU/unit-level scheduler-state fix.

## R02–R05

These tracks preserve the prior hardening findings but are intentionally not
started in this phase. In particular, daemon restart/crash state uncertainty
must not be relabeled as an R01 success.

