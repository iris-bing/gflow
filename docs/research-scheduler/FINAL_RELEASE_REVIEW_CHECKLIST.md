# Final Release Review Checklist

Current status: **GO FOR SUPERVISED RESEARCH USE**
Accepted candidate: `90e7e229daf58d8b63ae8e6f6057772fb1a1af57`
Historical NO-GO decisions below are retained as evidence; they are not the
current gate.

## Evidence and source review

- [x] Full cumulative diff reviewed from `v0.4.19-research.0`.
- [x] Historical, private, and public evidence locations reviewed.
- [x] No production source changes made during independent review.
- [x] No second scheduler, queue, or GPU state store found.
- [x] No auto-resubmission path accepted for unknown state.

## Verification

- [x] `cargo fmt --all --check` passed.
- [x] Full serial workspace tests passed: 416 unit, 32 daemon E2E, 17 integration,
  21 doctests with 3 ignored.
- [x] Clippy with `-D warnings` passed.
- [ ] `git diff --check` clean; historical documentation whitespace remains.
- [ ] NVML device count/index/UUID failure matrix is fail-closed.
- [ ] Lock-query I/O failure matrix is fail-closed.

## Release and PR

- [x] Origin and candidate HEAD verified.
- [x] PR #1 is OPEN, Draft, base `develop`, currently mergeable/clean.
- [ ] Independent review recorded on the PR.
- [ ] Required checks reported by GitHub.
- [ ] P0 findings fixed and regression-tested.
- [ ] PR approved and merged.
- [ ] Release created only after merge review.

## Supported scope gates

- [x] Process executor and supervised CPU lifecycle are evidenced.
- [x] Local/remote GPU evidence is retained with documented boundaries.
- [x] B.3 Job 15 adjudication is preserved without rewriting historical failure.
- [x] Native tmux recovery remains explicitly unverified.
- [x] Logout, linger, boot, reboot, and power-loss remain explicitly unverified.
- [x] Unified multi-host queue and system-level GPU isolation remain out of scope.
- [x] Unattended research is not declared ready.

## Decision

**NO-GO until F-001 and F-002 in `GFLOW_FINAL_INDEPENDENT_RELEASE_REVIEW.md`
are fixed, tested, and independently reviewed.**

## Remediation follow-up — 2026-12-11

The original NO-GO decision is preserved. F-001, F-002, and F-003 were fixed
and tested in `GFLOW_FINAL_RELEASE_BLOCKER_REMEDIATION_REPORT.md`. The current
implementation status is **READY FOR INDEPENDENT RE-REVIEW**; no merge, release,
GPU rerun, Mojito integration, or autonomous-research claim follows.

## Final Independent Delta Review — 2026-12-11

The candidate `642bbd0a9964ac20e04c6ed4f149b00f1d763f3c` is synchronized and
the independent CPU regression is green. F-003 is closed. F-001 and F-002 are
only partially closed: unmatched current GPU identities can leave a cached
slot available, and `gflowd down` can remove the lock after an indeterminate
identity verification result. Both remain P0 release blockers.

Independent report: `GFLOW_FINAL_INDEPENDENT_DELTA_REVIEW.md`.

Decision: **NO-GO — residual F-001/F-002 P0 paths require minimal fixes and a
fresh independent review.**

## Final Safety Invariant Closure — 2026-12-11

F-001 and F-002 implementation closure evidence is recorded in
`GFLOW_FINAL_SAFETY_INVARIANT_CLOSURE_REPORT.md`. The fixes are committed as
`ac4dc53` and `351cdad`; the full serial CPU suite and static checks pass.
This updates implementation readiness only. The original NO-GO is preserved
pending independent re-review and separately authorized GPU acceptance.

## Final Candidate GPU Acceptance — 2026-12-11

- [x] Candidate `90e7e229daf58d8b63ae8e6f6057772fb1a1af57` verified before testing.
- [x] F-001 and F-002 independently reviewed as CLOSED; no new P0.
- [x] Final local GPU Tests A–E passed on the authorized RTX 3060.
- [x] Job 5 command-wrapper failure retained as a harness error; Job 6 corrected
  the invocation and completed equivalent CUDA validation.
- [x] Job 7 daemon-child crash and offline completion recovered the same Job ID.
- [x] Job 8 Supervisor crash and temporary systemd user-unit adoption passed.
- [x] Approximate GPU use was 128 seconds of the 180-second budget.
- [x] No duplicate execution, conflicting daemon, or GPU leak remained.
- [x] Temporary services, runners, ports, and compute processes were cleaned.
- [x] B1/B2 private reports remain untracked and were not uploaded.
- [x] Working-tree `git diff --check` is clean after the two Markdown whitespace
  fixes; cumulative-range check still reports those historical lines in the
  already-accepted closure commit, with no source whitespace issue.

## Release preparation gates

- [x] Release notes, operations runbook, Agent contract, and this checklist
  describe supervised use only.
- [x] Proposed version is `v0.4.19-research.1`; no tag or release was created.
- [x] PR #1 remains OPEN / Draft with base `develop`; no merge or Ready action.
- [ ] Separate GitHub egress authorization for the new documentation commit.
- [ ] Independent review of the final documentation diff.
- [ ] Final maintainer approval before merge or release.

## Current decision

**GO FOR SUPERVISED RESEARCH USE.** This is a supported-scope decision, not a
merge, release, formal deployment, Mojito integration, or unattended-research
approval.
