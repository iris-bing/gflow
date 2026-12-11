# Agent Integration Contract

This contract describes the verified gflow v1 interfaces for supervised use by
Codex, Claude Code, and Mojito. It does not change Mojito or grant permission
to bypass Claude Code/Codex approvals.

## Host selection

Each scheduler is an independent host-local daemon. The caller must explicitly
select the host configuration and port before submitting work; a local CLI
does not silently place work on another host. For remote use, select the
remote scheduler through an SSH tunnel or a host-local Agent/MCP process.
Never infer a GPU from a hostname, and never omit the configured GPU allowlist.

## CLI contract

The following commands were verified from the accepted candidate CLI:

```bash
gbatch --gpus 1 --name <name> --conda-env <env> <executable> <arg>...
gqueue --output json
gjob show <job_id>
gjob log <job_id>
gcancel <job_id>
```

`gbatch` returns the scheduler Job ID immediately. `gjob show` is the
authoritative lifecycle query and includes the terminal state, allocated GPU
IDs, timing, and execution metadata. `gjob log` returns captured output.
`gcancel` requests cancellation and must be followed by `gjob show` to confirm
the terminal state and resource release. The Agent must not resubmit a job
whose state is unknown.

The normal lifecycle is:

1. Select one explicit host configuration.
2. Submit with `gbatch`; persist the returned Job ID.
3. Poll `gjob show` or `gqueue` until a terminal state.
4. Read `gjob log` and record the exit status.
5. On failure, inspect recovery evidence and durable state before retrying.

## MCP contract

The accepted binary provides a local stdio MCP server:

```bash
gflow mcp serve
```

Claude Code can register it with `claude mcp add --scope user gflow -- gflow
mcp serve`; Codex can register it with `codex mcp add gflow -- gflow mcp
serve`. The MCP client must run on the same host as the intended scheduler or
use the host's explicitly configured connection. The daemon remains a separate
long-lived process.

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
- **Finished:** exit status is zero and the scheduler released resources.
- **Failed, Cancelled, or Timeout:** treat as terminal. Preserve logs and
  exit/status evidence; only retry after an operator or experiment policy
  explicitly permits it.
- **Unknown after daemon failure:** fail closed. Inspect durable runner result,
  state, and recovery evidence; never automatically resubmit.

## Verification boundary

The CLI, process executor, host selection, real CUDA Job IDs, queueing, logs,
cancel/timeout behavior, durable state, offline completion, and supervised
recovery were verified within the documented scope. Mojito V5.0 request/response
mapping, PWA integration, Agent permission UX, and end-to-end research-data
writeback still require separate Mojito integration acceptance. This document
does not claim unattended research or unrestricted production readiness.
