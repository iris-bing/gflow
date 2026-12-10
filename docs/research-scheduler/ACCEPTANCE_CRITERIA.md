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
