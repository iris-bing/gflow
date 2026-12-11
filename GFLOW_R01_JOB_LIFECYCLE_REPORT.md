# R01-Q — Queued-Job Progression After GPU Release

Date: 2026-12-10<br>
Baseline: `v0.4.19-research.0` (`e3a5e2757e5d1f83a54203c1756d4aea2f5397a4`)
Branch: `fix/r01-job-lifecycle-reconciliation`

## Correct problem definition

R01-Q is the queue-progression race: an exclusive GPU job can start and end
between GPU monitor polls, leaving the scheduler's cached GPU availability
busy while a Pending job waits. The fix refreshes observations before every
scheduling pass and makes monitor publication compare against the scheduler's
cached state.

The historical problem “a completed experiment remains Running after daemon
restart” is not R01-Q. It remains R02/R03 evidence. Completion evidence,
exit-code recovery, running-job reattachment, crash recovery, and unattended
recovery are not accepted by this report. No independent R01-L terminal-state
bug was found during normal daemon operation.

## Fix boundary

The final net source change is the focused portion of upstream `68c5ad2`,
adapted to the 0.4.19 baseline. Upstream `4106e49` was reviewed but not
cherry-picked: its relevant behavior was not required after the corrected
RED/GREEN fixture, and the full commit also carries unrelated post-baseline
behavior. No second scheduler, queue, resource manager, or Mojito integration
was added.

## Validation

- Rust stable: `rustc 1.100.1`, `cargo 1.100.1`.
- Dependency acquisition succeeded outside the Codex Sandbox via crates.io;
  no system DNS, registry, CUDA, or GPU configuration was changed.
- `cargo fmt --all --check`: PASS.
- `cargo test --locked --all-features --workspace`: PASS — 412 unit tests,
  17 integration tests, and 18 doc-tests passed; 3 doc-tests were ignored by
  project configuration.
- `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`:
  PASS.
- Corrected RED/GREEN test:
  `multicall::gflowd::scheduler_runtime::event_loop::tests::job_failing_between_gpu_polls_frees_gpu_for_next_pass`.
  The identical test logic and fixture failed on the baseline because Job B
  remained Pending, and passed on this branch with Job B Running. The fixture
  explicitly models a terminal Job A with a stale busy cache; no GPU was used.
- No real GPU test was authorized or performed.

## Safety and compatibility

The change retains external-process protection, managed exclusive-job
ownership, shared-mode semantics, allowlisted slot lookup, and conservative
behavior when NVML observation is unavailable. Existing process and tmux
executor tests pass. NVML query-failure behavior remains an upstream safety
policy and is documented in the remediation report; it was not broadened by
R01-Q.

## Acceptance

**R01-Q ACCEPTED.** This is a CPU/unit-level queue-progression acceptance
only. It does not establish daemon restart recovery, crash recovery,
production persistence, unattended research, or Mojito readiness.

Rollback is a normal revert of the final R01-Q fix commit, or checkout of
`v0.4.19-research.0`; no force-push or history rewrite is required.
