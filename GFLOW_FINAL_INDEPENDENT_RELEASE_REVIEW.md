# Final Independent Release Review

Date: 2026-12-11
Reviewer role: independent release review
Candidate: `c0d2be96bfc6cfdd07fdb879d01dec31311b8e72`
Baseline: `v0.4.19-research.0` / `e3a5e2757e5d1f83a54203c1756d4aea2f5397a4`

## 1. Executive summary

Decision: **NO-GO**.

The candidate passes the independent CPU regression and Clippy checks, and the
reported local/remote GPU experiments provide useful bounded evidence. The PR
is currently mergeable according to GitHub, but two P0 safety findings remain
in the cumulative production source: uncertain NVML device discovery can leave
an old `available=true` cache usable for new allocation, and daemon lock-query
errors are converted into an apparent unlocked state. Either issue can violate
the project’s explicit fail-closed GPU and single-instance requirements.

No production source was modified in this review. The candidate must not be
merged or released until both findings have minimal fixes and targeted
regressions.

## 2. Method and independence

This review did not author R01–R05 or Stage A/B. It independently inspected the
full cumulative diff from the internal baseline through the candidate, all
available historical and private reports, public research-scheduler documents,
the relevant scheduler/supervisor/persistence source, PR metadata, and a fresh
serial CPU-only verification. Stage B.1 and B.2 private reports remain local
and were not copied into this public report.

## 3. Candidate and repository verification

- Origin: `https://github.com/iris-bing/gflow.git`.
- Branch: `fix/r01-job-lifecycle-reconciliation`.
- Local and origin branch HEAD: `c0d2be96bfc6cfdd07fdb879d01dec31311b8e72`.
- Cumulative scope: 26 commits, 52 changed files from the stated baseline;
  source, tests, manifests, public docs, and historical reports were reviewed.
- PR #1: OPEN, Draft, base `develop`, head matches the candidate.
- GitHub mergeability: `MERGEABLE`, merge state `CLEAN` at review time.
- Reviews: none recorded. Status checks: none reported.
- Working tree: only the pre-existing private B1/B2 reports are untracked;
  they were not staged or modified.

## 4. Independent verification

Fresh commands at the candidate HEAD:

- `cargo fmt --all --check`: PASS.
- `cargo test --locked --all-features --workspace -- --test-threads=1`:
  PASS — 416 unit tests, 32 daemon E2E tests, 17 integration tests, and 21
  doctests (3 ignored), 0 failures.
- `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`:
  PASS.
- `git diff --check`: FAIL on historical cumulative documentation whitespace
  (trailing Markdown double-space line breaks and blank EOF lines); no source
  compile or test failure was associated with this result.

No real GPU, remote host, formal service, or production scheduler was started
for this review.

## 5. Findings

### F-001 — P0 — NVML discovery failure is not fail-closed

- File/lines: `src/multicall/gflowd/scheduler_runtime/gpu.rs:21-43`,
  especially lines 22–25, 29–35; scheduling consumes the cached slot in
  `src/multicall/gflowd/scheduler_runtime/event_loop.rs:206-216`.
- Actual behavior: device-count failure returns `None` and leaves all cached
  slot availability unchanged. Device-index or UUID failure skips that device
  and also leaves its previous slot state unchanged. A slot previously marked
  available can therefore remain available when the current GPU inventory or
  identity is unknown.
- Expected behavior: any incomplete device inventory or identity/process
  observation must make the affected slot unavailable, or fail the scheduling
  pass closed until a complete trustworthy snapshot exists.
- Evidence: source review; existing tests cover only successful fake process
  observations and per-device process-query failure. No test covers device
  count, index, or UUID failure. The comments at lines 9–10 explicitly state
  that slots are left as-is on device-count failure.
- Reproduction conditions: a transient NVML device-count, device-index, or UUID
  query error after a slot was previously marked available, followed by a new
  scheduling pass.
- Impact: unknown external occupancy can be interpreted as idle, allowing
  unauthorized or conflicting GPU allocation. This violates GPU safety and
  the documented fail-closed rule.
- Release blocker: **YES**.
- Minimal action: represent refresh completeness explicitly and force affected
  slots unavailable on any discovery/identity failure; add test-only NVML
  failure fixtures for count/index/UUID failures and verify no queued job is
  assigned from stale availability.

### F-002 — P0 — Lock-query I/O errors are treated as unlocked

- File/lines: `src/multicall/gflowd/commands/lifecycle.rs:139-154`,
  `250-263`, and supervisor adoption/startup callers.
- Actual behavior: `lock_held_at()` returns `false` for every lock-query error.
  `daemon_lock_held()` therefore reports “not held”; `direct_daemon_pid()` may
  remove the lock file on that path, and supervisor startup can proceed as if
  no daemon exists.
- Expected behavior: inability to open, inspect, or query the lock must fail
  closed. The process must refuse stop, adoption, or replacement until the
  lock state is known.
- Evidence: source review. Existing tests cover stale locks, PID mismatch,
  duplicate supervisors, and normal identity checks, but not permission/I/O
  failure of the lock query.
- Reproduction conditions: lock path or runtime directory becomes inaccessible
  or returns an I/O error while an existing daemon or supervisor may still be
  active.
- Impact: a second daemon could be started or an instance lock record removed
  while ownership is ambiguous, violating duplicate-daemon protection and
  potentially causing duplicate GPU scheduling.
- Release blocker: **YES**.
- Minimal action: preserve `Result<bool>` through lock-state queries; treat
  query errors as “unknown” and refuse destructive cleanup, adoption, or new
  startup. Add injected lock-query failure tests.

### F-003 — P2 — Cumulative diff check is not clean

- File/lines: historical Markdown additions in cumulative commits and several
  research-scheduler documents.
- Actual behavior: `git diff --check v0.4.19-research.0..HEAD` reports trailing
  whitespace and blank EOF lines in historical report/document additions.
- Impact: maintenance noise only; no runtime safety impact.
- Release blocker: **NO**.
- Minimal action: normalize documentation in a separately authorized cleanup,
  or explicitly waive the formatting-only finding in review policy.

## 6. Evidence matrix

| Capability | Independent result | Evidence boundary |
|---|---|---|
| Queue progression | PASS | CPU regression and cumulative tests |
| Completion persistence | PASS within tested daemon-crash scope | Stage A.1, B.3, targeted E2E |
| Normal restart | PASS within direct/process CPU scope | R02 tests and full E2E |
| Daemon crash recovery | PASS within tested direct/process scope | R03/R04 tests and B.3 |
| Supervisor recovery | PASS within tested isolated scope | 32 daemon E2E tests |
| Process identity / adoption | PASS for tested identity cases | lifecycle and supervisor tests |
| GPU external occupancy | Historical bounded PASS | Stage B.1/B.2 private evidence; not rerun |
| NVML failure safety | **FAIL / unverified fail-closed** | F-001; missing discovery-failure matrix |
| Local real CUDA | Historical/B.3 bounded PASS | local RTX 3060 evidence; not rerun |
| Remote real CUDA | Historical bounded PASS | private Stage B.2 evidence; not rerun |
| Native tmux recovery | NOT TESTED | outside verified support |
| Logout/linger/boot/reboot | NOT TESTED | explicitly unsupported/unverified |
| Power-loss durability | NOT TESTED | distinct from daemon crash consistency |
| Unified multi-host queue | NOT SUPPORTED | independent schedulers only |
| CLI compatibility | PASS by regression/source review | full CPU suite and existing interfaces |
| Existing Dashboard | CONDITIONAL | no independent browser rerun in this review |

## 7. Safety and recovery assessment

The tested lifecycle ordering persists terminal scheduler state before executor
cleanup, and durable runner results are reconciled before cleanup. Process
identity checks include PID/PGID/start time and are rechecked before signals in
the tested paths. The supervisor has duplicate-instance and bounded-retry
tests. These are meaningful strengths, but they do not offset F-001/F-002:
resource safety is a release blocker even when normal-path recovery passes.

The `KillMode=process` service design preserves child work across supervisor
failure, but it increases the importance of explicit stop cleanup and is only
verified within the documented user-level isolated scope. Host reboot,
power-loss, last logout, and linger were not independently established.

## 8. Privacy, license, and provenance

The cumulative candidate diff contains no detected credentials, tokens, private
GPU UUIDs, remote hostnames, private research data, or raw private logs. The
public repository retains generalized report language only. The B1/B2 complete
reports remain untracked and local. The repository contains the upstream
license and preserves upstream attribution; the only manifest dependency change
reviewed here is the `sha2` dependency used for instance binding.

## 9. PR and branch strategy

GitHub currently reports the PR as mergeable and clean, but it is still Draft,
has no recorded reviews, and has no reported checks. Do not merge, rebase,
change the base, force-push, or mark Ready in response to this review.

The base `develop` points at the stated v0.4.19 research baseline while
`main` has unrelated newer upstream mirror commits. Keep PR #1 based on
`develop`; after F-001 and F-002 are fixed and independently tested, update the
PR with a new reviewable commit and request a fresh review. A later stable
release should be cut from the reviewed integration branch, not directly from
the fork mirror `main`.

Suggested future PR title:

> Research Scheduler: GPU execution reliability and supervised recovery hardening

Suggested description sections: project scope; v0.4.19 baseline; R01–R05
reliability changes; Stage A corrections; CPU safety gate; local and remote
GPU evidence; B.3 offline completion adjudication; supported configurations;
known limitations; rollback plan; and independent review status. Do not claim
autonomous or unrestricted production readiness.

## 10. Supported scope after this review

Until the P0 findings are fixed, the candidate is not approved for GPU release.
The evidence supports only continued supervised CPU validation in isolated
environments. After the fixes, the intended first release scope may be
reconsidered as supervised use of the process executor on independently
managed local/remote schedulers, with explicit GPU allowlists and user-level
hosting. Native tmux recovery, logout/linger, boot/reboot, power-loss,
system-level isolation, unified multi-host scheduling, and unattended research
remain out of scope.

## 11. Required next actions

1. Fix F-001 with a fail-closed complete GPU-observation contract and targeted
   device-count/index/UUID failure tests.
2. Fix F-002 with fail-closed lock-query error propagation and injected lock
   I/O tests covering startup, adoption, stop, and replacement.
3. Re-run the full serial CPU suite, Clippy, formatting, and diff checks.
4. Re-audit cumulative privacy and the two private GPU reports; no GPU rerun is
   implied by this report until the safety fixes are reviewed.
5. Request a fresh independent review, then decide whether to leave Draft and
   merge PR #1. Do not start formal deployment or Mojito integration first.

## 12. Final release decision

**NO-GO.** The candidate has strong normal-path and recovery evidence, but the
two P0 findings directly affect the supported GPU safety boundary. There is no
recommendation to merge PR #1, publish a release, deploy a service, or begin
Mojito integration until the minimal fixes and regressions are complete.
