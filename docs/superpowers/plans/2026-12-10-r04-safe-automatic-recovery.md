# R04 Safe Automatic Recovery Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Add and verify a bounded native `gflowd supervise` command that automatically restarts only its exact direct daemon child and reuses R03 recovery.

**Architecture:** The supervisor owns an independent runtime flock and starts the existing direct daemon with `--direct-internal`. It waits for the child, records JSONL recovery evidence, and restarts after non-zero failure with a finite delay/budget. It never touches jobs, reservations, runner metadata, or GPU state.

**Tech Stack:** Rust 2021, clap, tokio signal/timers, libc flock, existing gflow direct/process executor and daemon E2E harness.

**Spec:** `docs/superpowers/specs/2026-12-10-r04-safe-automatic-recovery-design.md`

## Global Constraints

- CPU-only; no new GPU authorization is assumed.
- Reuse R03 durable runner recovery; never resubmit a job.
- Do not install formal systemd services or enable linger.
- Do not change Mojito or develop a second scheduler/state database.
- Keep recovery bounded and fail closed for unknown state.
- Push only reviewed code/tests/report to the existing branch and Draft PR #1.

## Review Focus

- Supervisor SIGTERM while a child is running must stop without restart — covered by the explicit-stop E2E.
- A second supervisor must fail at its own lock, without touching the daemon — covered by duplicate-supervisor test.
- A child that exits repeatedly must stop at the retry budget — covered by crash-loop test.
- A daemon that is still alive must never be replaced — covered by the healthy-child/startup guard test.
- A recovered runner must keep its Job ID and execute once — covered by running/offline/queue E2E tests.

---

### Task 1: Add the bounded supervisor command

**Files:**
- Create: `src/multicall/gflowd/supervisor.rs`
- Modify: `src/multicall/gflowd/cli.rs`
- Modify: `src/multicall/gflowd/commands.rs`
- Modify: `src/multicall/gflowd/mod.rs`

**Interfaces:**
- Produces `gflowd supervise [--max-restarts N] [--restart-delay-secs N] [daemon overrides]`.
- Produces a runtime supervisor lock and JSONL recovery evidence under the existing gflow data/log directory.

- [ ] Step 1: Add the CLI command and test its argument defaults and bounds; run the focused unit test and observe the missing command/handler failure.
- [ ] Step 2: Implement `supervisor::run(config_path, overrides, verbosity, max_restarts, restart_delay)` with an independent flock, exact child spawning through existing daemon start args, SIGTERM/SIGINT handling, finite restart budget, and evidence logging.
- [ ] Step 3: Run focused supervisor unit tests; verify duplicate lock, successful child exit, non-zero restart, and retry exhaustion behavior.
- [ ] Step 4: Format and review the diff for absence of job/GPU/state mutation logic.
- [ ] Step 5: Commit the implementation and unit tests as one independent R04 commit.

### Task 2: Add CPU-only automatic-recovery E2E coverage

**Files:**
- Modify: `tests/daemon_e2e_test.rs`

**Interfaces:**
- Consumes the `gflowd supervise` command and the existing direct/process sandbox helpers.
- Produces evidence for Job ID preservation, marker uniqueness, queue ordering, exit code, daemon PID replacement, and cleanup.

- [ ] Step 1: Add failing E2E tests for automatic running-job recovery, offline success/failure, pending queue recovery, repeated crash, duplicate trigger, explicit stop, normal restart compatibility, and crash-loop limit.
- [ ] Step 2: Run the new tests against the baseline and confirm failure because no supervisor command exists.
- [ ] Step 3: Adapt the isolated harness only as needed to start/stop the supervisor by exact PID; never use global kill commands.
- [ ] Step 4: Run the focused suite and verify all automatic-recovery scenarios pass without duplicate markers or jobs.
- [ ] Step 5: Commit the E2E tests separately from the implementation if the implementation commit is already complete.

### Task 3: Review existing official mechanisms and document R04

**Files:**
- Create: `GFLOW_R04_SAFE_AUTOMATIC_RECOVERY_REPORT.md`
- Modify: `docs/research-scheduler/RELIABILITY_TRACKER.md`
- Modify: `docs/research-scheduler/ROADMAP.md`
- Modify: `docs/research-scheduler/ACCEPTANCE_CRITERIA.md`

- [ ] Step 1: Record the native/systemd/tmux/minimal-supervisor comparison, safety contract, negative tests, retry policy, and verified hosting/executor scope.
- [ ] Step 2: Run the complete formatter, workspace test, clippy, and diff checks; record fresh results.
- [ ] Step 3: Perform a separate self-review against the R04 acceptance criteria and explicitly list unverified tmux/systemd/GPU/R05 boundaries.
- [ ] Step 4: Commit the report and roadmap updates.

### Task 4: Publish the reviewed R04 result

- [ ] Step 1: Audit changed files for credentials, private paths, hostnames, GPU UUIDs, private logs, or research data.
- [ ] Step 2: Push the reviewed commits to `fix/r01-job-lifecycle-reconciliation` using normal authorization.
- [ ] Step 3: Update existing Draft PR #1 without creating or merging a PR.
- [ ] Step 4: Verify remote HEAD equals local HEAD and leave all temporary supervisor/daemon/job processes stopped.
