# R03 Unexpected Daemon Failure Recovery Design

## Intent

Verify whether the current R01-Q/R02 fork already recovers durable process jobs
after an unexpected daemon SIGKILL. The acceptance target is Level 0 within a
manually restarted, direct-hosted, process-executor, CPU-only scope.

## Approach

The preferred approach is to reuse the existing durable runner metadata/result
files and startup reconciliation. Alternative approaches—automatic stale-lock
cleanup, a second recovery service, or a new queue—are outside R03 and belong
to R04/R05. A source patch is permitted only if a controlled crash test exposes
a concrete current-fork defect.

## Verification scope

- Kill only the verified isolated daemon PID with SIGKILL.
- Confirm runners continue independently of the daemon.
- Manually start the replacement daemon through the existing direct test host.
- Verify running-job adoption, offline success, offline exit 7, pending queue
  continuation, duplicate prevention, and a limited repeated crash.
- Record stale-instance/manual intervention separately; do not call it
  unattended recovery.
- Do not use real GPUs, shared servers, Mojito, formal services, or R04/R05
  mechanisms.

## Design decision

Add focused daemon E2E tests and the R03 report. Keep production code unchanged
unless the tests reproduce a Level 2 or Level 3 defect in the current fork.
