# R02 Normal Daemon Restart Recovery Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Make the normal maintenance restart path preserve and re-adopt live jobs without changing explicit stop or cancel semantics.

**Architecture:** Reuse the existing SIGUSR2 reload handoff and durable runner metadata. `gflowd stop` remains a terminating operation; `gflowd restart` invokes the same preserve-running-jobs handoff with the requested configuration, then verifies the replacement daemon. The regression suite proves the baseline destructive behavior and the patched running/completed/pending-job recovery behavior in isolated CPU-only daemons.

**Tech Stack:** Rust, Tokio, Axum, tmux/direct daemon hosting, existing process executor and journal state.

**Spec:** User-supplied R02 Normal Daemon Restart Recovery task specification.

## Global Constraints

- Only R02; do not start R03–R05.
- CPU-only isolated runtime; no real GPU authorization in this round.
- Do not modify formal installations, Mojito, drivers, CUDA, system services, or upstream.
- Preserve explicit `gflowd stop` and job cancellation semantics.
- No automatic re-submission when execution state is unknown; fail closed.
- Keep R01-Q source and test behavior intact.
- Do not publish a release, merge PR #1, or force-push.

## Review Focus

- A restart must not kill a live runner or change its Job ID; test with process identity and execution count.
- A runner that finishes while the daemon is offline must recover its durable exit result exactly once; test result artifact and terminal state.
- Pending work must survive handoff and start only after the recovered reservation is released; test running-plus-pending jobs.
- Explicit stop must still terminate managed work; test the unchanged destructive path.
- Direct and tmux hosting must not silently use different configuration or lose the replacement daemon; test both when the environment supports them.

### Task 1: Preflight, official semantics, and baseline RED

**Files:**
- Create: `docs/superpowers/plans/2026-12-10-r02-normal-restart-recovery.md`
- Read/record: existing historical reports and current daemon lifecycle source
- Test: existing isolated daemon E2E harness

- [ ] Confirm branch, local/remote HEAD, clean tree, R01-Q commits, and docs-only delta between `e5fbb307573d7abfe96c367688ccc3cdfd29ee5b` and `cde4d36e39097dfa8871ca49112658cc87a8882b`.
- [ ] Run the existing process handoff regression and inspect historical restart logs/scripts to distinguish reload, restart, and stop.
- [ ] Add one minimal R02 restart regression test that records a running job's PID/start identity, invokes the current normal restart path, and asserts the baseline terminates or loses the live runner; run it and capture the expected RED result before production changes.

### Task 2: Minimal preserve-running-jobs restart path

**Files:**
- Modify: `src/multicall/gflowd/commands.rs` and lifecycle command modules
- Modify: `docs/src/zh-CN/reference/gflowd-reference.md` and relevant English lifecycle docs if needed
- Test: `tests/daemon_e2e_test.rs` and focused command/lifecycle tests

**Interfaces:**
- Consumes: existing `handle_reload`, `DaemonStartOptions`, durable process runner handoff, and `TestSandbox`.
- Produces: `gflowd restart` behavior that preserves live runners while `gflowd stop` remains terminating.

- [ ] Implement the smallest shared restart/handoff helper; preserve explicit stop and cancellation behavior and keep configuration/override propagation intact.
- [ ] Add tests for running-job survival, stable Job ID, no duplicate execution, and explicit stop termination.
- [ ] Run the focused tests and verify GREEN; if direct hosting cannot safely hand off without a separate path, record the limitation rather than weakening safety.

### Task 3: Completion, pending queue, and repeated-handoff regression coverage

**Files:**
- Modify: `tests/daemon_e2e_test.rs` or the smallest existing scheduler test module

- [ ] Add CPU-only cases for completion during the handoff window, non-zero exit recovery, running-plus-pending jobs, consecutive restarts, duplicate completion evidence, and unknown/mismatched runner identity fail-closed behavior using existing durable-runner fixtures.
- [ ] Run each new case RED/GREEN as applicable and retain only tests that exercise real behavior rather than test-only state-file fabrication.
- [ ] Run the R01-Q regression test to prove queue progression remains intact.

### Task 4: Documentation, review, and verification

**Files:**
- Create: `GFLOW_R02_NORMAL_RESTART_RECOVERY_REPORT.md`
- Modify: `docs/research-scheduler/RELIABILITY_TRACKER.md`
- Modify: `docs/research-scheduler/ROADMAP.md`
- Modify: `docs/research-scheduler/ACCEPTANCE_CRITERIA.md`

- [ ] Record official reload/restart/stop semantics, historical evidence, root cause, source diff, RED/GREEN evidence, runtime timeline, recovery level, limitations, R03 dependency, rollback method, and Before/After matrix without private paths, UUIDs, IPs, credentials, or raw private logs.
- [ ] Perform a separate self-review of the final net diff for correctness, resource safety, compatibility, and scope; explicitly disclose self-review if no independent reviewer is available.
- [ ] Run `cargo fmt --all --check`, `cargo test --locked --all-features --workspace`, and `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings` with fresh output.
- [ ] Commit the R02 implementation and documentation as an independent commit (or a small ordered series), push the current branch, update Draft PR #1 cumulative notes, and do not merge.
