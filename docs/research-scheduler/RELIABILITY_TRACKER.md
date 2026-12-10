# Reliability Tracker

## R01-Q — Queue Progression / GPU Availability Reconciliation

- Status: ACCEPTED for the CPU/unit-test boundary.
- Baseline: v0.4.19-research.0.
- Final branch: fix/r01-job-lifecycle-reconciliation.
- Fix: refresh GPU observations before each scheduling pass and publish
  availability changes relative to the scheduler cache.
- Retained upstream basis: focused 68c5ad2 behavior only. The unrelated
  4106e49 follow-up is reviewed but not retained.
- Evidence: baseline RED and patched GREEN use the same stale-cache fixture;
  the full workspace suite, fmt, and Clippy pass.
- No real GPU test or new GPU budget was used.

## Problem classification

- R01-Q: queued job cannot progress after a GPU release observed between
  monitor polls — accepted above.
- R01-L: no separate terminal-state bug was reproduced during normal daemon
  operation in this phase.
- R02/R03/R04: daemon restart/crash state recovery, completion evidence,
  reattachment, and stale-instance recovery remain open and frozen.
- R05: production persistence remains open and frozen.

A passing R01-Q does not promote any recovery track or establish unattended
research readiness.
