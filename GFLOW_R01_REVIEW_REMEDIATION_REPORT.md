# R01-Q Review Remediation and Final Acceptance

Date: 2026-12-10<br>
Repository: public fork `iris-bing/gflow`<br>
Baseline: `v0.4.19-research.0` / `e3a5e2757e5d1f83a54203c1756d4aea2f5397a4`<br>
Candidate branch: `fix/r01-job-lifecycle-reconciliation`<br>
PR: https://github.com/iris-bing/gflow/pull/1

## Review findings and disposition

| Finding | Before | After | Evidence |
|---|---|---|---|
| Problem Definition | Misaligned R01 wording | R01-Q queue progression; restart/crash retained as R02/R03 | Updated lifecycle report, tracker, roadmap, criteria |
| Cargo Dependencies | BLOCKED by Sandbox DNS/cache | Resolved through approved external crates.io fetch | `cargo fetch --locked` |
| Build | NOT TESTED | PASS | workspace test build completed |
| RED Test | NOT TESTED / weak fixture | PASS evidence: baseline fails | isolated worktree at tagged baseline |
| GREEN Test | NOT TESTED | PASS | identical fixture passes on candidate |
| Regression Suite | NOT TESTED | PASS | 412 unit, 17 integration, 18 doc-tests; 3 ignored |
| GPU Safety | REVIEW REQUIRED | PASS for R01-Q boundary; upstream failure semantics unchanged | source audit plus existing allocation/executor tests |
| Upstream Follow-up | REVIEW REQUIRED | evaluated; 4106e49 not required and not retained | commit diff comparison |
| Documentation | Inconsistent | corrected and privacy-clean | report/tracker/roadmap/criteria |
| PR Base | REVIEW REQUIRED | changed from fork main to develop | PR metadata after update |
| Privacy | private checkout path present | removed; no credentials, UUIDs, hosts, IPs, or raw logs found | tracked-file audit |
| Independent Review | PENDING | self-review, explicitly identified | this report |

## Problem reclassification

R01-Q covers only stale GPU availability and Pending queue progression after a
job release between monitor polls. It does not cover a completed job remaining
Running after daemon restart. That historical behavior remains in R02/R03,
along with completion/exit-code recovery, reattachment, crash recovery, and
unattended recovery. No separate R01-L terminal-state bug was reproduced while
the daemon remained normally running.

## Cargo and test-environment diagnosis

The initial Sandbox attempt had a missing cached `anyhow` package and could not
resolve `index.crates.io`; the repository had a normal `Cargo.lock`, no custom
Cargo registry configuration, and Rust stable was available in the user-level
toolchain. An explicitly approved Sandbox-external `cargo fetch --locked`
completed from crates.io. The first in-Sandbox test run then compiled but
failed 41 mock-server tests because Sandbox seccomp denied local port binding;
371 tests passed. The same locked command outside Sandbox passed fully.

No system DNS, proxy, registry mirror, CUDA, driver, or system service was
changed. Fork Actions were enabled, but the existing PR had no workflow runs;
local evidence was therefore used instead of waiting indefinitely for CI.

## RED evidence

The isolated worktree was checked out at `v0.4.19-research.0`. The exact test
logic used by GREEN was added with test-only NVML instrumentation. It submits
Job A and queued Job B, fails Job A, then explicitly leaves the GPU slot's
cached availability stale/busy before the completion scheduling pass.

Test: `job_failing_between_gpu_polls_frees_gpu_for_next_pass`<br>
Expected baseline result: Job B remains Pending and the assertion for Job B
starting fails.<br>
Actual baseline result: **RED**, `left: None`, `right: Some(2)`.

The test compiled and failed at the target assertion, not due to dependencies,
network, or fixture setup.

## GREEN evidence

The identical test and fixture ran on the candidate branch. The new
pre-scheduling GPU refresh observed the empty synthetic process set, cleared
the stale busy cache, and allowed Job B to start exactly once.

Actual candidate result: **GREEN**, 1 passed, 0 failed; Job A terminal and Job
B Running. No real GPU was used.

## Build and regression results

- `cargo fmt --all --check`: PASS.
- `cargo test --locked --all-features --workspace`: PASS.
  - 412/412 unit tests.
  - 17/17 integration tests.
  - 18/18 doc-tests; 3 ignored by project configuration.
- `cargo clippy --locked --all-features --workspace --all-targets -- -D warnings`:
  PASS.
- Existing process and tmux executor coverage: PASS within the workspace
  suite.

## GPU safety audit

The reviewed `slot.available = occupied_by_shared` branch is present in the
official v0.4.19 baseline and in upstream 68c5ad2/4106e49; R01-Q did not
introduce it. Its meaning is conservative for exclusive allocation: when NVML
process inspection fails and no managed shared job owns the slot, availability
is false and the reason is `nvml_query_failed`. A managed exclusive job also
keeps the slot unavailable. A managed shared job preserves the existing native
shared-mode semantics; this is not an authorization to use shared mode for the
exclusive research path.

The patch does not remove the external-process check, allowlist filtering,
ignored-process mechanism, or managed-job ownership checks. Existing scheduler
property tests cover no GPU over-allocation, index conflicts, shared/exclusive
conflicts, cancellation release, and memory constraints. No safety regression
was observed. A full NVML-failure matrix requires injectable device-level NVML
fixtures and is outside this minimal R01-Q patch; it remains a follow-up test
task rather than being falsely marked as real-device coverage.

## Upstream follow-up evaluation

`68c5ad2` supplies the required pre-scheduling refresh, observation
testability, monitor cache comparison, and focused regression. `4106e49` adds
availability publication paths and other changes in a later source context,
including unrelated post-0.4.19 behavior. The corrected RED/GREEN test shows
no missing R01-Q logic after the focused adaptation. Its full commit is not
retained; no off-hours scheduling, reservation feature, or unrelated handler
change was imported.

## Branch, PR, and rollback

The PR was initially based on fork `main`, which was not the research baseline.
The intended maintenance base is `develop`, which points exactly at
`v0.4.19-research.0`; PR #1 was updated to target `develop`. The candidate is
the complete net diff from that tag, not merely the last fix commit.

Rollback is a normal `git revert` of the final R01-Q fix commit, or a private
checkout of `v0.4.19-research.0`. No force-push, public history rewrite,
upstream PR, package publication, or deployment was performed.

## Privacy review

The tracked-file audit found no credentials, tokens, GPU UUIDs, IP addresses,
hostnames, SSH configuration, or raw private logs. The initialization report's
local checkout path was removed. Remaining `/home/user`-style strings are
generic source fixtures/examples, not personal environment data.

## Independent review

No separate Reviewer Agent was available in this session. The final source
review was therefore a clearly identified self-review covering correctness,
resource safety, compatibility, maintainability, branch consistency, and
privacy. It must not be represented as an independent external approval.

## Final candidate

Final candidate commit: `e5fbb307573d7abfe96c367688ccc3cdfd29ee5b`<br>
PR base: `develop` at `e3a5e2757e5d1f83a54203c1756d4aea2f5397a4`<br>
PR state: open, draft, not merged.

## Final decision

**R01-Q ACCEPTED.** The queue-progression fix is accepted for the verified
CPU/unit-test operating scope. This decision does not claim daemon restart
recovery, crash recovery, automatic recovery, production persistence,
unattended research, GPU production readiness, or Mojito V5.0 readiness.

Merge remains subject to the user's approval.
