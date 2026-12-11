# Final Production Acceptance Plan

This is a checklist only. R05 does not execute it.

## Source and lifecycle review

- Review the cumulative R01–R05 diff with an independent reviewer.
- Confirm lock ownership, PID/start-time identity, stop semantics, bounded
  retry, durable runner adoption, and CLI compatibility.
- Verify no second scheduler, queue, GPU state store, or resubmission path.

## Local RTX 3060

- Reconfirm live GPU identity and authorization before every test.
- Run normal CUDA submission, queue progression, external occupancy protection,
  failure, cancellation, timeout, daemon restart/crash recovery, persistent
  supervisor hosting, and cleanup within an explicit budget.

## Remote validation

- Obtain fresh authorization for the exact remote GPU; historical GPU 2
  authorization is not inherited automatically.
- Verify SSH disconnect, long CUDA job, queue sharing, daemon recovery,
  persistent hosting, GPU safety, and cleanup.

## Remaining safety matrix

- Exercise NVML/GPU query failure and critical crash windows.
- Validate native tmux recovery only if explicitly selected for support.
- Validate systemd lifecycle and cgroup behavior in an accessible user-manager
  environment.
- Validate last logout/linger only with explicit permission.
- Use boot-identity simulation for reboot reconciliation; do not reboot a shared
  host as part of this plan.

## Release decision

Choose exactly one after evidence review: GO, CONDITIONAL GO, or NO-GO. State
the supported hosting mode and executor type; do not generalize unsupported
combinations.

## Integration gate

Only after final production acceptance may the team consider PR review/merge, a
stable release, formal deployment, or Mojito V5 integration.

Stage A result: **CONDITIONAL ACCEPTANCE** for supervised CPU validation only.
The Stage A report is the authoritative evidence record; it does not authorize
Stage B, GPU testing, formal service installation, or Mojito integration.

Stage A.1 result: **ACCEPTED within the verified direct/process CPU-only scope**.
Completion evidence is now persisted before runner cleanup, with fail-closed
retention when persistence fails. This is a bounded lifecycle correction, not a
promotion to unattended research or a substitute for the remaining systemd,
GPU, remote, logout, reboot, and Job 11 validation.

Stage A.2 result: **ACCEPTED — Level 0 within the verified local CPU-only
systemd supervisor-crash scope**. The generated unit uses `KillMode=process`
and the supervisor adopts a surviving daemon by verified identity. This does
not authorize autonomous research, GPU/remote deployment, logout/linger,
reboot validation, formal service installation, or Mojito integration.

Final CPU Safety Gate result: **PASS** within the local CPU-only process and
isolated user-systemd scope. Adopted-daemon termination, configuration binding,
systemd cleanup, nested retry bounds, completion persistence, and the complete
serial regression suite are accepted. Stage B requires a new explicit GPU
budget and supervised execution; GPU, remote, logout, linger, reboot, and
unattended claims remain open.

Stage B.2 result: **CONDITIONAL GO FOR SUPERVISED RESEARCH USE** for the
authorized remote GPU with the process executor and independently hosted user
level systemd supervisor. Real CUDA, queueing, external occupancy protection,
SSH disconnect, daemon crash, supervisor crash, failure, cancellation, timeout,
and cleanup passed. Full-daemon-downtime completion did not reach Level 0;
native tmux, last logout, linger, boot, and reboot remain untested. Do not
promote this result to autonomous research or Mojito integration.

Stage B.3 result: **ACCEPTED — TEST DESIGN CORRECTED** for local RTX 3060,
process executor, and supervised daemon-child crash recovery. Corrected tests
observed durable CUDA success and exit-7 failure results while the daemon was
offline, recovered the original Job IDs, and advanced a persisted queued job
without duplicate execution or GPU leakage. Historical Job 15 remains a
service-stop/cgroup teardown result and is not evidence against daemon-only
offline completion recovery. Remote, tmux, logout/boot, and unattended claims
remain unverified.
