# Reliability Tracker

## R01-Q — Queue Progression / GPU Availability Reconciliation

- Status: ACCEPTED for the CPU/unit-test boundary.
- Baseline: v0.4.19-research.0.
- Final branch: fix/r01-job-lifecycle-reconciliation.
- Fix: refresh GPU observations before each scheduling pass and publish
  availability changes relative to the scheduler cache.
- Retained upstream basis: focused 68c5ad2 behavior only. The unrelated
  4106e49 follow-up is reviewed but not retained.
- Evidence: baseline RED and patched GREEN use the same stale-cache fixture;
  the full workspace suite, fmt, and Clippy pass.
- No real GPU test or new GPU budget was used.

## Problem classification

- R01-Q: queued job cannot progress after a GPU release observed between
  monitor polls — accepted above.
- R01-L: no separate terminal-state bug was reproduced during normal daemon
  operation in this phase.
- R02: normal restart recovery is accepted at Level 0 for the verified
  direct/process CPU-only path; tmux and systemd-hosted restart coverage remains
  bounded as documented in the R02 report.
- R03: unexpected daemon failure recovery is accepted at Level 0 for the
  verified manually restarted direct/process CPU-only path; see the R03 report.
- R04: safe automatic recovery is accepted within the verified direct/process,
  CPU-only scope; tmux/systemd/persistence and unknown external-state cases
  remain bounded as documented in the R04 report.
- R05: production persistence is partially resolved. The generated user unit
  now hosts `gflowd supervise` with bounded outer restart policy and explicit
  stop routing, but this environment denied `systemctl --user`, so service,
  logout, cgroup, and reboot persistence remain unverified.

A passing R01-Q does not promote any recovery track or establish unattended
research readiness.

Stage A subsequently fixed and tested the stop-during-recovery-delay race and
confirmed real user-manager access outside the sandbox. It did not promote R05
to autonomous use: service-hosted in-flight job recovery still failed safely
rather than reaching Level 0, and logout/boot/GPU scopes remain untested.

## Stage A.1 — Completion Persistence and Crash Consistency

- Status: ACCEPTED within the verified direct/process CPU-only scope.
- Root cause: terminal runner evidence was cleaned after the in-memory transition
  but before the deferred durable state save; a replacement daemon could therefore
  see `Running` with no evidence and fail closed as `Failed`.
- Fix: persist terminal state synchronously before executor cleanup; retain evidence
  when persistence fails.
- Evidence: `GFLOW_STAGE_A1_COMPLETION_PERSISTENCE_REPORT.md`, offline success and
  exit-7 recovery, queue recovery, and runner re-adoption E2E tests.
- This does not change the Stage A conditional acceptance or establish unattended
  research readiness. Job 11/systemd cgroup, GPU, remote, logout, and reboot scopes
  remain separate.

## Stage A.2 — Service cgroup Safety

- Status: **ACCEPTED — Level 0 within the verified local CPU-only systemd
  supervisor-crash scope**.
- Root cause: the generated unit's default `KillMode=control-group` killed the
  daemon, runner, and payload when only the supervisor failed.
- Fix: generated units use `KillMode=process`; replacement supervisors verify
  and adopt the exact locked daemon identity instead of spawning a duplicate.
- Evidence: `GFLOW_STAGE_A2_CGROUP_SAFETY_REPORT.md`, isolated RED/GREEN
  systemd run, Job 1/2 completion, and 31/31 serial daemon E2E tests.
- GPU, remote, logout/linger, reboot, and unattended research remain
  unverified and are not promoted by this result.

## Final CPU Safety Gate

- Status: **PASS** for the local CPU-only process-executor and isolated
  user-systemd lifecycle boundary.
- G1 adopted-daemon stop re-verifies identity before forced termination and
  reports signal failures.
- G2 adoption requires a non-secret binding of instance paths, config sources,
  environment, and daemon overrides; mismatches fail closed.
- G3 systemd cancel, timeout, explicit stop, and post-adoption crash recovery
  passed with no residual owned processes.
- G4 nested crash-loop testing reached `recovery_exhausted` and systemd
  ultimately entered `failed` after its bounded start limit.
- G5 completion persistence and recovery regressions passed.
- Full serial regression: 416 unit, 32 daemon E2E, 17 integration, 21 doctest
  (3 ignored), 0 failures. See `GFLOW_FINAL_CPU_SAFETY_GATE_REPORT.md`.
- This permits a separately authorized supervised Stage B GPU acceptance; it
  does not establish GPU, remote, reboot, or unattended readiness.

## Stage B.2 — Remote GPU Final Acceptance

- Status: **CONDITIONAL GO FOR SUPERVISED RESEARCH USE** for the authorized
  remote GPU, process executor, and independently hosted user-level systemd
  test instance.
- Real evidence: CUDA smoke, two-client shared queue, exclusive allocation,
  external occupancy protection, SSH disconnect independence, failure/cancel/
  timeout, daemon SIGKILL recovery, and supervisor SIGKILL recovery passed.
- Boundary: completion during complete daemon downtime did not reach Level 0;
  the payload failed safely when the transient service was stopped. Native tmux
  executor, last logout, linger, boot, and reboot remain untested.
- Evidence: `GFLOW_STAGE_B2_REMOTE_GPU_FINAL_ACCEPTANCE_REPORT.md` (private
  remote identity details are intentionally kept out of public documentation).
- This result does not establish autonomous research readiness or authorize
  Mojito integration.

## Stage B.3 — Offline completion recovery

- Status: **ACCEPTED — TEST DESIGN CORRECTED** within the local RTX 3060,
  process-executor, supervised scope.
- Historical remote Job 15 is classified as an invalid service-stop/cgroup
  injection; its evidence remains preserved in the Stage B.2 report.
- Correct daemon-only SIGKILL testing verified durable success and failure
  reconciliation plus persisted queued-job progression without duplicate
  execution or GPU leakage.
- Evidence: `GFLOW_STAGE_B3_OFFLINE_COMPLETION_RECOVERY_REPORT.md`.
- Remote, tmux, logout/boot, and unattended research claims remain open.

## Final release blocker remediation

- Status: **READY FOR INDEPENDENT RE-REVIEW** after F-001/F-002/F-003 remediation.
- F-001 fails closed on incomplete NVML discovery and recovers on complete observation.
- F-002 propagates unknown daemon lock state through lifecycle and supervisor paths.
- F-003 cumulative documentation diff check is clean.
- Evidence: `GFLOW_FINAL_RELEASE_BLOCKER_REMEDIATION_REPORT.md`.
- The original NO-GO remains; GPU, autonomous research, Mojito, and production deployment are not authorized.

### Final Safety Invariant Closure — 2026-12-11

- F-001 residual stale-cache allocation path closed by exact managed UUID/index coverage (`ac4dc53`).
- F-002 residual identity/lock ambiguity path closed by explicit `Result<bool>` propagation and probe-held unlink (`351cdad`).
- Evidence: `GFLOW_FINAL_SAFETY_INVARIANT_CLOSURE_REPORT.md`.
- Independent re-review and separately authorized GPU acceptance remain required; no release decision changes here.

## R06 — Inference shutdown and GPU release

Opened 2026-12-16. Priority P0. Scope is the supervised process executor.
[Development handoff and acceptance matrix](R06_RUNTIME_HANDOFF.md).

| Item | Evidence so far | Required next evidence | Status |
|---|---|---|---|
| R06-A | Some jobs timed out long after the last output write. A local shutdown prototype exists outside GFlow. | Reproduce a hanging worker locally, demonstrate bounded exit, preserve failure codes and output hashes. | OPEN |
| R06-B | A later terminal record and an empty process sample cannot establish release time. | Test delayed release, identity conflicts, shared devices, missing observations, restart and queue progression. Verify with a newly authorized GPU job. | OPEN |

No cause has been assigned to the driver, scheduler or engine. Record each
baseline and candidate commit, test results, independent review, rollback
check and owner decision here before changing either status. Existing R01–R05
results and historical handoff acceptance retain their original scope.
