# Research Scheduler: GPU execution reliability and supervised recovery hardening

## Scope

This PR carries the R01 queue-lifecycle correction and the independently
reviewed F-001/F-002 safety closure for the `iris-bing/gflow` research fork.
It targets `develop` and remains a Draft pending maintainer review.

## Baseline and core changes

- Based on official upstream gflow v0.4.19.
- Correct queued-job progression after GPU release.
- Require current identity-consistent GPU observations before allocation.
- Fail closed on unknown daemon identity, lock ownership, and process identity.
- Preserve durable completion and supervised daemon/Supervisor recovery paths.

## Independent review and acceptance

- Final Safety Invariant Independent Review: F-001 **CLOSED**, F-002
  **CLOSED**, no new P0.
- CPU evidence: 423 unit tests, 32 daemon E2E tests, 17 integration tests, 18
  doctests (3 ignored), fmt and Clippy checks passed. The historical timing
  failure and unchanged isolated rerun are both retained in the report.
- Final candidate GPU acceptance: local RTX 3060 Tests A–E passed within
  approximately 128 seconds of the authorized 180-second budget.
- Job 5's malformed command wrapper was a harness submission error; Job 6
  completed the corrected equivalent CUDA validation.

## Supported release scope

**GO FOR SUPERVISED RESEARCH USE** with independent local/remote schedulers,
explicit host and GPU selection, process executor, queueing, external
occupancy protection, durable state, verified offline completion, supervised
daemon/Supervisor recovery, CLI, and the existing dashboard within the tested
scope.

## Known limitations

This PR does not claim a unified multi-host queue, automatic cross-host
placement, system-level GPU isolation, native tmux recovery, last-logout or
linger persistence, boot/reboot or power-loss recovery, or unrestricted
unattended research. Mojito integration remains a separate acceptance gate.

## Rollback

Retain durable state and logs, stop the candidate through the explicit
`gflowd stop` protocol, and restore the prior user-owned binary/configuration.
Do not resubmit jobs with unknown state or delete recovery evidence.

## Release proposal

Proposed tag: `v0.4.19-research.1`. This task does not create the tag, merge the
PR, or publish a GitHub Release.
