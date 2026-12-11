# R03 Unexpected Daemon Failure Recovery Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Establish controlled SIGKILL recovery evidence for the current gflow fork and apply only a minimal source fix if a real crash-recovery defect is reproduced.

**Architecture:** Reuse the existing process executor's durable runner metadata/result files and startup `recover_running_jobs` reconciliation. Tests use isolated direct-hosted daemons and manually start a replacement after killing only the verified test PID.

**Tech Stack:** Rust, Tokio, Cargo integration tests, direct process executor, isolated temporary directories.

**Spec:** `docs/superpowers/specs/2026-12-10-r03-crash-recovery-design.md`

## Global Constraints

- CPU-only; no real GPU authorization is assumed.
- Do not implement R04 automatic stale-instance cleanup or R05 persistence services.
- Do not auto-resubmit unknown jobs; fail closed.
- Preserve R01-Q, R02, explicit stop/cancel, process and tmux executor behavior.
- Use the current branch and existing Draft PR #1; do not merge or create a PR.

## Review Focus

- Daemon SIGKILL must not kill the detached runner — test running-job survival and identity.
- Offline completion must not cause re-execution — test unique start/finish markers.
- Non-zero result must remain failure — inspect durable result exit code 7 before replacement and terminal state after replacement.
- Pending work must wait for recovered ownership — test group concurrency ordering.
- Repeated recovery must be idempotent — test two bounded crash/restart cycles and one final completion.

---

### Task 1: Baseline and recovery test fixtures

**Files:**
- Modify: `tests/daemon_e2e_test.rs`
- Test: new R03 direct/process crash-recovery tests

**Interfaces:**
- Consumes existing `TestSandbox`, `wait_for_runner_pid`, `wait_for_job_state`, and direct daemon startup.
- Produces focused SIGKILL test evidence without production behavior changes.

- [ ] Add a test-only helper that SIGKILLs the sandbox daemon after verifying its child PID and waits for its health endpoint to become unreachable.
- [ ] Add `process_executor_recovers_running_job_after_daemon_sigkill` with a marker-bearing long job; assert runner liveness, same Job ID, one start marker, and final Finished after manual replacement startup.
- [ ] Add `process_executor_recovers_offline_success_after_daemon_sigkill`; wait for the durable result while the daemon is offline, then assert replacement finalizes the original Job without a second start.
- [ ] Add `process_executor_recovers_offline_failure_exit_code_after_daemon_sigkill`; use exit code 7, assert the result artifact contains 7 while offline, and assert the original Job becomes Failed after replacement.
- [ ] Add `process_executor_recovers_pending_queue_after_daemon_sigkill`; use a group limit of 1 and assert the queued Job waits until the adopted Job finishes.
- [ ] Add `process_executor_recovers_after_two_bounded_daemon_sigkills`; crash/restart a long job twice and assert one execution and stable Job ID.
- [ ] Run the focused tests on current HEAD and classify the result as ALREADY SUPPORTED, RED, or unsafe.

### Task 2: Root-cause decision and minimal implementation

**Files:**
- Modify only the production file implicated by Task 1, if any.
- Modify: `tests/daemon_e2e_test.rs` if a regression test needs correction.

**Interfaces:**
- Consumes Task 1’s reproducible failure evidence.
- Produces either no production change (current recovery already supported) or one minimal fix with a matching regression.

- [ ] If all crash scenarios pass, preserve production code and document the existing mechanisms and manual replacement boundary.
- [ ] If a scenario fails, trace the failure through persistence, runner status, startup reconciliation, and scheduling before changing code.
- [ ] Implement only the smallest source change that fixes the reproduced failure; do not add automatic stale-instance cleanup or a second scheduler.
- [ ] Re-run the exact failing test RED/GREEN cycle and the focused R01/R02 regressions.

### Task 3: R03 report and roadmap update

**Files:**
- Create: `GFLOW_R03_CRASH_RECOVERY_REPORT.md`
- Modify: `docs/research-scheduler/RELIABILITY_TRACKER.md`
- Modify: `docs/research-scheduler/ROADMAP.md`
- Modify: `docs/research-scheduler/ACCEPTANCE_CRITERIA.md`

**Interfaces:**
- Consumes test logs, commit SHA, and Task 2 classification.
- Produces the required Before/After matrix, recovery timeline, limitations, R04 dependencies, and acceptance decision.

- [ ] Record baseline SHA, daemon PID/Job IDs from isolated tests, crash windows, manual restart/stale-lock actions, and cleanup evidence without private host/GPU data.
- [ ] Distinguish E2E verified, source analysis, unit tested, and NOT TESTED; do not claim unattended recovery.
- [ ] Update roadmap/tracker/criteria for R03 only and preserve R04/R05 as frozen.

### Task 4: Full verification, review, commit, and PR update

**Files:**
- Review the complete R03 diff and report.

- [ ] Run `cargo fmt --all --check`.
- [ ] Run `cargo test --locked --all-features --workspace`.
- [ ] Run `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`.
- [ ] Perform a separate self-review if no reviewer agent is available; check safety, identity validation, no duplicate execution, no private data, and R01/R02 compatibility.
- [ ] Create separate implementation/test and report commits as needed, push the current branch, and append R03 notes to Draft PR #1 without merging.
