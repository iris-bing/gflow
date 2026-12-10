# Project Scope

## Goal

Maintain a reproducible gflow fork for safe, supervised research GPU
execution, with minimal divergence from upstream.

## In scope

- Single-host GPU discovery and scheduling.
- Job lifecycle correctness, queue progression, cancellation, timeout, and
  resource release.
- Reproducible source baselines and CPU-first regression tests.
- Safe, public documentation of generalized evidence.

## Out of scope

- A cross-host central scheduler.
- A second GPU resource manager.
- Mojito changes or formal production deployment.
- Unattended recovery claims before recovery is independently verified.

## Known limits

Upstream gflow is a single-node scheduler. External GPU occupancy is handled
conservatively. Daemon restart/crash recovery remains a separate R02/R03/R04
track and must not be inferred from R01 queue-progression results.

