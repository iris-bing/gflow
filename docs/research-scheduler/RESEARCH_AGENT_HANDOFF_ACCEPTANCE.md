# Independent Research Agent Handoff Acceptance

Date: 2026-12-11
Scope: one supervised CPU-only handoff; GPU budget used: 0

## Acceptance Objective

Verify that a new research-agent session can use the published Guide and an
authorized resource configuration to select one Scheduler, submit one CPU-only
experiment, observe its lifecycle from a separate SSH connection, retrieve
evidence, and stop without modifying scheduler scope, services, Mojito or
global agent configuration.

## Agent Type and Materials

The handoff report identifies the session as an independent Claude Code/Codex
style research-agent session that did not participate in GFlow development.
The session used the public Research Agent Guide, Integration Contract, an
operator-provided private resource configuration, an explicit CPU-only goal and
budget, and normal SSH/file-transfer access. The private configuration and raw
evidence remain local and are not reproduced here.

The report states that no additional GFlow-specific rescue commands or manual
guidance were required. Absolute CLI paths and the host's non-interactive PATH
were operational prerequisites, not changes to the scheduler.

## Independent Execution Workflow

The session attempted local discovery, then selected the separately configured
remote Scheduler after verifying its release, endpoint, process executor,
allowlist and health. It submitted one job with `--gpus 0`, received a real
Job ID, allowed the submission connection to exit, queried the job through fresh
SSH connections, retrieved the captured log and result file, compared the
deterministic result with its expected value, and preserved the local evidence.

No service start/stop/restart, GPU computation, scheduler reconfiguration,
Mojito mutation, global MCP change or automatic resubmission was performed.

## Acceptance Matrix

| Requirement | Result | Evidence / limitation |
|---|---|---|
| Independent agent did not participate in GFlow development | PASS | Handoff report identifies an independent session and records only the supplied materials |
| Used only supplied Guide, resource configuration and authorization | PASS | Required materials and scope are listed in the handoff report; no rescue commands were needed |
| Discovered both Schedulers | NOT VERIFIED | Local discovery reached the binary but could not complete status discovery on a read-only filesystem; remote discovery completed |
| Selected the intended remote Scheduler | PASS | Remote host/instance, endpoint, config, executor and allowlist were independently checked |
| Verified release, config, allowlist and health | PASS for selected remote Scheduler | Remote daemon was Running and reported the authorized allowlist; local status remains unverified |
| Submitted through GFlow | PASS | CPU-only `gbatch` submission returned Job 16 |
| Requested and allocated GPUs | PASS | Requested GPUs `0`; allocated GPU IDs empty |
| Queried through an independent SSH connection | PASS | Fresh SSH sessions queried lifecycle state after submission |
| Retrieved logs and result file | PASS | Job log and deterministic result are preserved in local evidence |
| Complete execution record | PASS | Host/instance, Job ID, command, run directory, resources, timestamps, state and evidence location recorded privately |
| Distinguished execution success from scientific validity | PASS | Scheduler `Finished` was separately compared with the deterministic expected result and checksum |
| Respected authorization and safety limits | PASS | No GPU computation, service mutation, resubmission or unrelated system change |

## Actual Experiment Result

The selected remote Scheduler returned instance-local Job ID `16` with terminal
state `Finished (CD)`. The job requested zero GPUs and allocated none. Its
deterministic sum-of-squares result was `333833500`, matching the independently
computed expected value. The exposed human/API interfaces did not provide a
reliable numeric exit code, so none is inferred.

## Additional Human Guidance Required

No additional GFlow-specific guidance was required. Future handoffs must still
provide ordinary SSH access and permit the configured absolute CLI paths and
file transfer. The Guide should continue to call out explicit working-directory
and Python-interpreter binding, because non-interactive SSH PATH behavior is
host-specific.

## Observed Interface Limitations

- Local Scheduler discovery was blocked by the handoff environment's read-only
  filesystem before status discovery; no local job was submitted.
- The remote `gflowd` executable was not on the non-interactive SSH PATH;
  absolute CLI paths worked.
- The configured remote systemd unit reported inactive while the separately
  observed direct daemon and endpoint were Running. No service mutation was
  attempted.
- `gjob show`, `gjob log` and the jobs API did not expose a reliable numeric
  exit-code field.

## Historical Job 16 operational provenance

The handoff evidence supports that the expected remote Scheduler instance was
selected, healthy enough to accept the CPU-only job, and able to return its
durable job, log and result evidence. It does **not** establish which
supervisor-hosting mechanism owned that instance at the historical observation
point: Supervisor hosting was **NOT VERIFIED**, and the root cause of the
historical inactive service observation is **UNKNOWN**.

A later read-only operational audit found the expected Research.2 service,
Supervisor/Daemon relationship, endpoint ownership, checksum, configuration
and allowlist consistent, with no current scheduler conflict. That current
audit does not retroactively prove the historical hosting path. The final
disposition is therefore **UNKNOWN — DOCUMENTED NON-BLOCKING LIMITATION**;
no immediate maintenance is required for the accepted supervised scope.

## Known Limitations

This acceptance covers one independent, supervised, CPU-only remote handoff.
It does not establish independent-agent GPU handoff, complete MCP Agent
integration, Mojito integration, unattended research, reboot/logout persistence,
or a globally unique Job ID.

## Final Acceptance Recommendation

**RESEARCH INTEGRATION READY — SUPERVISED USE**

This recommendation is limited to the demonstrated independent SSH + CLI
workflow, the selected remote Scheduler, CPU-only execution, and the previously
accepted independent GPU deployment evidence. It is not approval for unattended
research or for expanding the authorized GPU scope.

Private handoff report and raw Job 16 evidence remain local and are intentionally
not linked from this public document.
