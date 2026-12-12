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
- Unattended research claims without independent-agent handoff and separate
  permission/resource acceptance.

## Known limits

Upstream gflow is a single-node scheduler. External GPU occupancy is handled
conservatively. Local and remote deployments are separate schedulers; this fork
does not provide cross-host placement or a global job identity.
