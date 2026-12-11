# gflow Research Scheduler v1

Status: **GO FOR SUPERVISED RESEARCH USE**
Proposed version: `v0.4.19-research.1`
Accepted candidate: `90e7e229daf58d8b63ae8e6f6057772fb1a1af57`

## Provenance

This release is the `iris-bing/gflow` research fork based on official upstream
`AndPuQing/gflow` v0.4.19 (`e3a5e2757e5d1f83a54203c1756d4aea2f5397a`). The
existing internal tag `v0.4.19-research.0` is the starting research baseline.
The proposed `.1` name distinguishes this supervised research candidate from
upstream tags and is not created by this preparation task.

## Objective

Provide a reproducible single-host GPU scheduler for supervised research,
preserving upstream behavior while closing the reviewed job-lifecycle,
GPU-observation, daemon-identity, persistence, and recovery safety gaps.

## Supported features

- Explicit local or remote host selection with independent schedulers.
- Process executor with asynchronous job submission and durable job state.
- Shared queue, exclusive GPU allocation, explicit GPU allowlist, and
  conservative external occupancy detection.
- Failure, cancellation, timeout, job logs, CLI status, and web dashboard.
- Verified daemon-child crash recovery, offline completion reconciliation, and
  user-level Supervisor recovery within the tested operating scope.
- `gflowd supervise`, optional user-level systemd hosting, and the existing
  MCP server for local Agent clients.

## Reliability and safety improvements

- R01 queue progression preserves queued jobs after GPU release.
- F-001 requires current, complete, identity-consistent GPU observations before
  new allocation; unknown or failed observations fail closed.
- F-002 treats unknown daemon identity and lock state as errors and refuses
  signalling, adoption, conflicting startup, or unsafe lock removal.
- Durable runner results and persisted state support verified offline completion
  recovery without automatic resubmission.

## Acceptance evidence

- Independent CPU safety review: F-001 **CLOSED**, F-002 **CLOSED**, no new P0.
- CPU evidence: 423 unit tests, 32 daemon E2E tests, 17 integration tests, 18
  doctests (3 ignored), plus fmt and Clippy checks; one timing-sensitive E2E
  failure was retained and passed on unchanged isolated rerun.
- Final local GPU candidate acceptance: Tests A–E passed on the RTX 3060;
  approximately 128 seconds of the authorized 180-second budget were used.
- Job 5's malformed single-string command was a harness submission error and
  is retained as such; Job 6 used the corrected argument form and completed
  equivalent real CUDA recovery validation.
- No remote GPU was re-tested in this final-candidate task; historical remote
  evidence is not promoted to final-candidate remote acceptance.

## Supported configurations

The verified configuration is a Linux host with NVIDIA driver/NVML access,
explicit GPU allowlist, the process executor, persistent user-owned state, and
either a foreground `gflowd supervise` process or the tested user-level
systemd-hosted supervisor. Independent local and remote schedulers are
supported; there is no central cross-host scheduler.

## Known limitations

Native tmux executor recovery, last-logout persistence, linger, automatic boot
startup, host reboot, power-loss durability, system-level GPU isolation, and
unrestricted unattended research are not supported claims. GPU occupancy is
sampled and is not kernel isolation. Unknown job state is fail-closed; do not
resubmit until durable state and recovery evidence are inspected.

## Upgrade and rollback

Build and install into a user-owned location, preserve the existing state and
log directories, and validate the explicit configuration before starting. Use
`gflowd restart` for a lossless maintenance handoff and `gflowd stop` for an
intentional terminal stop. Roll back the candidate binary/configuration while
retaining durable state and evidence; do not delete state as a rollback step.
No formal installation, tag, or GitHub Release is performed by this task.
