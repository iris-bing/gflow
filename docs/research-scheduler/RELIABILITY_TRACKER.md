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
