# Agent Integration Contract

This contract describes the verified gflow v1 interfaces for supervised use by
an external research agent. It does not change Mojito, configure Claude
Code/Codex, or grant permission to bypass approvals.

## Host selection

Each scheduler is an independent host-local daemon. The caller must explicitly
select the scheduler host, instance configuration and port before submitting
work. A local CLI does not silently place work on another host. For remote use,
the preferred interface is the remote CLI through SSH; an HTTP tunnel does not
provide remote filesystem semantics. Never infer a GPU from a hostname, and
never omit the configured GPU allowlist.

## CLI contract

The following commands were verified from the accepted candidate CLI:

```bash
gbatch --gpus 1 --name <name> --conda-env <env> <executable> <arg>...
gqueue --output json
gjob show <job_id>
gjob log <job_id>
gcancel <job_id>
```

`gbatch` returns the scheduler-local Job ID immediately. `gjob show` is the
authoritative lifecycle query and includes terminal state, allocated GPU IDs,
timing and execution metadata. `gjob log` returns captured output. The human
facing `gjob show` output does not print a stable numeric exit-code field, and
`gjob log` is output capture rather than a guaranteed exit-code report. Use
durable runner evidence or event/API data when a numeric exit code is required.
`gcancel` requests cancellation and must be followed by `gjob show` to confirm
the terminal state and resource release. The Agent must not resubmit a job
whose state is unknown.

The normal lifecycle is:

1. Select one explicit host configuration.
2. Submit with `gbatch`; persist the returned Job ID.
3. Poll `gjob show` or `gqueue` until a terminal state.
4. Read `gjob log`, record the terminal state, and obtain a numeric exit code
   only from durable runner or event/API evidence when available.
5. On failure, inspect recovery evidence and durable state before retrying.

## MCP contract

The accepted binary provides a local stdio MCP server:

```bash
gflow mcp serve
```

The MCP client must run on the same host as the intended scheduler or use the
host's explicitly configured connection. A handshake and tools listing were
verified; Claude Code/Codex end-to-end registration and permission handling were
not independently verified. Do not change global MCP configuration as part of
normal research execution. The daemon remains a separate long-lived process.

## HTTP and dashboard contract

The daemon exposes the following verified host-local endpoints:

- `/ui` — existing dashboard.
- `/health`, `/status`, `/info` — availability and scheduler identity.
- `/jobs`, `/jobs/{id}/log`, `/jobs/{id}/log/content` — jobs and logs.
- `/events`, `/stats`, `/metrics` — live events and observability.
- `/jobs/{id}/cancel` — cancellation endpoint for an authorized operator.

Agents should prefer the CLI/MCP contract and use HTTP for diagnostics or an
existing dashboard integration. The dashboard is not an authorization layer.

## Failure and recovery states

- **Scheduler unavailable:** health/status cannot be reached, or CLI reports
  that the daemon is not running. Preserve the Job ID and stop issuing new
  submissions until the host is available.
- **Queued/Pending:** the scheduler has accepted the Job ID but has not yet
  allocated a GPU. Do not duplicate-submit.
- **Running:** execution is active; use the displayed Job ID and logs.
- **Finished:** the runner completed successfully and the scheduler released
  resources; use durable/API evidence for the numeric exit code when required.
- **Failed, Cancelled, or Timeout:** treat as terminal. Preserve logs and
  exit/status evidence; only retry after an operator or experiment policy
  explicitly permits it.
- **Unknown after daemon failure:** fail closed. Inspect durable runner result,
  state, and recovery evidence; never automatically resubmit.

## Verification boundary

The CLI, process executor, explicit host selection, real CUDA Job IDs, queueing,
logs, cancellation/timeout behavior, durable state, offline completion and
supervised recovery were verified within the documented scope. Mojito request /
response mapping, PWA integration, Agent permission UX and end-to-end
research-data writeback still require separate acceptance. This document does
not claim unattended research or unrestricted production readiness.

## Field-level execution contract

| Field | Source / interface | May be absent | Verification |
|---|---|---|---|
| Scheduler Host / Instance | External resource configuration | Yes, if caller omits it | Required in an external record; gflow supplies no global instance ID |
| Job ID / name | `gbatch` response, `/jobs`, `gjob show` | Name may be absent; ID is required after accepted submission | Runtime verified |
| State / reason | Job model, `/jobs`, `gjob show` | Reason may be absent | Runtime verified; `Unknown` is not a native state |
| Run directory / command / script | Job model, `/jobs`, `gjob show` | Command or script is one of the two | Runtime verified |
| Requested / allocated GPUs | Job model, `/info`, `gjob show` | Allocation is absent before Running | Runtime verified |
| Submitted / started / finished / runtime | Job model and `gjob show` | Started/finished absent while nonterminal | Runtime verified |
| Exit code | Durable runner result; event/API when emitted | Not stable in `gjob show` | Durable recovery verified; CLI field not stable |
| Log location / content | Data-path convention, `gjob log`, log API | Content may be unavailable during failure | Runtime verified |
| Failure reason | Job reason, runner result, logs and recovery evidence | May require combining sources | Runtime verified within supervised scope |

External systems must identify a job as `Scheduler Host + Scheduler Instance + Job ID`. Numeric IDs alone are not globally unique or permanently stable across state reset/restoration. GFlow does not define a Mojito Research Run schema in this release.
