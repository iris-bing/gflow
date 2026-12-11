# R05 Production Daemon Persistence Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Adapt the existing optional systemd user service to host the R04 supervisor and document the verified and unverified persistence boundary.

**Architecture:** Reuse `gflowd supervise`, daemon locks, durable runner state, and existing lifecycle commands. Change only generated unit argv/policy and add focused tests/docs; do not add another watchdog or scheduler.

**Tech Stack:** Rust, clap, systemd user unit text, Cargo tests, Markdown.

**Spec:** `docs/superpowers/specs/2026-12-10-r05-production-persistence-design.md`

## Global Constraints

- CPU-only persistence scope; no real GPU, host reboot, sudo, linger, PAM/logind, CUDA, NVIDIA, Mojito, or formal production deployment.
- Do not automatically re-submit or adopt jobs with uncertain identity/state.
- Preserve R01–R04 behavior and use incremental commits.
- Push only the reviewed branch changes to the existing origin and update Draft PR #1.

## Review Focus

- Generated unit must start `gflowd supervise`, not a second independent daemon — pinned by systemd unit generation test.
- Explicit service stop must route through the existing stop protocol — pinned by `ExecStop` assertion and lifecycle tests.
- Systemd restart policy must not create unbounded crash recovery — pinned by start-rate-limit assertions.
- Unit command must preserve config and GPU override arguments — pinned by argv generation tests.
- Documentation must not claim unavailable user-manager/logout/reboot evidence — pinned by report review and `git diff --check`.

---

### Task 1: Adapt generated systemd unit

**Files:**
- Modify: `src/multicall/gflowd/commands/systemd.rs`
- Test: `src/multicall/gflowd/commands/systemd.rs` unit tests

**Interfaces:**
- Consumes existing `DaemonStartOptions` and supervisor CLI defaults.
- Produces a generated `ExecStart` for `gflowd supervise` and an explicit `ExecStop`.

- [ ] Write failing tests asserting `ExecStart` contains `gflowd supervise`, preserves config/overrides, includes bounded restart policy, and includes `ExecStop`.
- [ ] Run the focused test and verify it fails because the unit still starts the daemon directly.
- [ ] Implement the smallest argv/unit-text helpers needed for supervisor hosting.
- [ ] Run focused tests and then the existing gflowd command tests.
- [ ] Commit as `feat: host gflow supervisor in user service`.

### Task 2: Verify R04 lifecycle boundaries

**Files:**
- Modify: `tests/daemon_e2e_test.rs` only if a missing focused regression is found.
- Modify: `src/multicall/gflowd/supervisor.rs` only if a reproduced race requires a minimal fix.

**Interfaces:**
- Uses existing unique temporary XDG directories and direct/process executor fixtures.
- Must not add a second state or recovery mechanism.

- [ ] Run targeted stop-during-delay, supervisor-signal-during-delay, duplicate-instance, crash-loop, and maintenance-restart tests.
- [ ] If a real failure is reproduced, add a failing regression test, make the minimal fix, and rerun affected R04 tests.
- [ ] If no failure is reproduced, record `NOT REPRODUCED` rather than changing code.
- [ ] Commit any necessary follow-up separately.

### Task 3: Operations and acceptance evidence

**Files:**
- Create: `docs/research-scheduler/OPERATIONS.md`
- Create: `GFLOW_R05_PRODUCTION_PERSISTENCE_REPORT.md`
- Create: `docs/research-scheduler/FINAL_PRODUCTION_ACCEPTANCE_PLAN.md`
- Modify: `docs/research-scheduler/RELIABILITY_TRACKER.md`
- Modify: `docs/research-scheduler/ROADMAP.md`
- Modify: `docs/research-scheduler/ACCEPTANCE_CRITERIA.md`

- [ ] Record environment checks, selected hosting mode, process/cgroup analysis, exact blocked operations, and test evidence.
- [ ] Document safe install/start/status/maintenance-stop/rollback commands without presenting unverified commands as passed.
- [ ] Include the required Before/After matrix and final R05 decision.
- [ ] Run documentation checks and `git diff --check`.
- [ ] Commit report and operational documentation as `docs: record R05 persistence acceptance`.

### Task 4: Full verification and delivery

- [ ] Run `cargo fmt --all --check`.
- [ ] Run `cargo test --locked --all-features --workspace`.
- [ ] Run `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`.
- [ ] Verify no test service, daemon, supervisor, runner, or tmux session remains.
- [ ] Audit diff for private paths, server details, UUIDs, credentials, and raw private logs.
- [ ] Push the reviewed commits to `origin/fix/r01-job-lifecycle-reconciliation` and update Draft PR #1.
