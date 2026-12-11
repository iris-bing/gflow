# Stage A.1 Completion Persistence Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Make process-executor completion reconciliation crash-consistent so a completed job cannot become Failed or execute twice when the daemon crashes around terminal-state persistence.

**Architecture:** Preserve the existing durable runner result and metadata lifecycle, and change only the completion transition/cleanup ordering or startup reconciliation needed by evidence. Use existing scheduler state persistence and idempotent terminal transitions; do not add a second state store or transaction framework.

**Tech Stack:** Rust, Tokio, MessagePack scheduler snapshots, JSON durable runner evidence, Cargo tests/E2E.

**Spec:** Stage A.1 task attachment `54dcfabb-ebc9-4794-a797-40d3bd85587d`.

## Global Constraints

- CPU-only; no GPU, remote host, Job 11 cgroup work, Stage A.2, Stage B, Mojito, formal service, linger, sudo, reboot, or force push.
- Keep original Job ID and never resubmit an uncertain experiment.
- Preserve R01-Q/R02/R03/R04 behavior and existing snapshot/journal compatibility.
- Cleanup is allowed only after terminal state persistence has a real success guarantee; persistence failure is fail-closed.

## Review Focus

- Result cleanup before terminal persistence: test leaves evidence available after a simulated persistence failure.
- Completed result with persisted Running state: test restores Finished and exit code without rerun.
- Non-zero result: test restores Failed with the exact exit code.
- Duplicate/late evidence: test is idempotent and does not double-release resources.
- Missing/invalid evidence: test fails closed without inventing success.

### Task 1: Trace and reproduce the completion window

**Files:**
- Inspect: `src/multicall/gflowd/executor.rs`, `src/multicall/gflowd/scheduler_runtime/{jobs,monitors,event_loop}.rs`, persistence/state modules, existing daemon E2E tests.
- Test: existing scheduler-runtime tests and one focused regression test.

- [ ] Trace runner result creation, event handling, terminal transition, state save, and cleanup.
- [ ] Add the smallest deterministic RED test for the observed completed-result/persisted-Running recovery behavior.
- [ ] Run baseline at `109005916308c2b2f67e232066c82ce284ce61c1` and record the exact failure.

### Task 2: Implement one minimal crash-consistency fix

**Files:**
- Modify only the source files identified by Task 1.
- Test: the RED test plus success/failure/idempotency regressions.

- [ ] Preserve completion evidence until terminal-state persistence is confirmed, or make startup reconciliation consume the still-present result before declaring failure.
- [ ] Keep cleanup idempotent and fail closed on persistence failure.
- [ ] Run the focused tests GREEN before broader tests.

### Task 3: Runtime validation and documentation

**Files:**
- Create: `GFLOW_STAGE_A1_COMPLETION_PERSISTENCE_REPORT.md`.
- Modify: reliability tracker, acceptance criteria, final production acceptance plan.

- [ ] Run direct/process CPU baseline, success, exit-code-7, crash-window, duplicate-evidence, and pending-queue checks.
- [ ] Clean all temporary daemons, runners, services, ports, and test artifacts.
- [ ] Document exact root cause, crash window, evidence, limitations, and Stage A.1 decision.

### Task 4: Verification and delivery

- [ ] Run fmt, locked workspace tests, Clippy, diff/privacy audit.
- [ ] Commit implementation/tests separately from report/docs.
- [ ] Push `fix/r01-job-lifecycle-reconciliation`, update Draft PR #1, and verify remote HEAD equals local HEAD.
