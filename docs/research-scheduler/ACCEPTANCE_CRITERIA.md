# R01-Q Acceptance Criteria

R01-Q is accepted only when:

- the queued-job progression failure is reproduced against the tagged baseline;
- the identical regression passes on the focused patch;
- GPU availability is refreshed before scheduling and no duplicate allocation
  or premature release is introduced;
- cargo fmt, the locked all-features workspace tests, and Clippy pass;
- existing process and tmux executor coverage remains green;
- source, branch, PR, privacy, rollback, and review evidence are consistent.

R01-Q acceptance does not imply daemon restart/crash recovery, persistence,
automatic recovery, unattended research, or production readiness.

## R02 — Normal daemon restart recovery

R02 is accepted at Level 0 only for the verified direct-hosted,
process-executor, CPU-only maintenance path: `gflowd restart` must use the
SIGUSR2 handoff, preserve the runner and Job ID, recover durable completion
evidence, preserve pending work, and avoid duplicate execution. Explicit
`gflowd stop` remains terminating. Systemd service restart and unexpected
daemon failure are outside this acceptance and remain R03/R05 work.
