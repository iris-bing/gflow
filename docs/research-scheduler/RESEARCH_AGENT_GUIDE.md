# Research Agent Guide for gflow v0.4.19-research.2

This guide is for a Claude Code or Codex session that did not participate in gflow development. It documents supervised execution only and does not grant GPU permission.

## Discover and select a host

Read the user-provided resource configuration first and select exactly one Scheduler Host and Instance. Verify release, config path, endpoint, executor and allowlist with `gflowd status --config "$GFLOW_CONFIG"`, `curl -fsS "$GFLOW_ENDPOINT/info"`, and `gflowd --version`.

A GPU can be visible to NVML, available to the scheduler, and authorized for the experiment; these are different facts. Never infer authorization from availability. Local and remote schedulers are independent: there is no shared queue or automatic cross-host placement. For remote use, prefer the remote CLI through SSH; an HTTP tunnel does not provide remote filesystem semantics.

## Submit executable scripts

Use an absolute script path, explicit working directory, Python executable, arguments, environment and time limit. A script should `cd` to its result directory and `exec` the absolute Python executable.

Examples: `gbatch --gpus 1 --time 00:30:00 --name experiment-7 /absolute/path/to/experiment.sh`; remote: `ssh <remote-host-alias> 'gbatch --gpus 1 --name remote-exp /absolute/path/to/experiment.sh'`.

`--gpus N` requests N GPUs; it does not expand authorization or disable other GPUs. `--time` is a time limit, not a scientific-completion guarantee. `--conda-env` is explicit; do not assume an activated shell environment is inherited.

The Process executor treats one quoted command string as one executable path. That caused verified failed smoke attempts. Do not submit `"python train.py --arg value"` as one executable; use a script or an executable plus separate arguments.

## Track jobs and retrieve results

Persist the returned numeric Job ID together with Scheduler Host and Instance. Use `gqueue -a`, `gjob show JOB_ID`, and `gjob log JOB_ID` against the selected scheduler.

Native states are `Queued`, `Hold`, `Running`, `Finished`, `Failed`, `Cancelled`, and `Timeout`. `Pending` is display vocabulary for queued work; `Unknown` is an external agent judgment when scheduler or durable evidence cannot establish state.

If a submission response is lost, do not submit again. Search the selected scheduler by host, instance, time window and unique job name, then inspect durable state and logs. If state remains uncertain, stop and request human judgment.

`gjob show` and `/jobs/{id}` expose command/script, working directory, requested GPUs, allocated GPU IDs, timestamps, runtime, state and reason where present. `gjob log` exposes captured output. Durable runner results record exit code for recovery, but current human-facing `gjob show` does not print a stable numeric exit-code field; do not invent one. The experiment owns metrics, checkpoints, result files and scientific validity.

## Cancellation and recovery

Use `gcancel JOB_ID`, then `gjob show JOB_ID` and `gjob log JOB_ID`. On `Failed`, `Cancelled`, `Timeout`, daemon unavailability or recovery, preserve the Job ID and evidence before retrying. Never automatically resubmit an unknown state. Do not start, stop or restart a formal scheduler, enable linger, delete a lock, expand GPU count or extend a budget without explicit human authorization.

## CLI, HTTP and MCP

The preferred supervised interface is SSH plus host-local CLI. HTTP is useful for diagnostics and the dashboard, not authorization. MCP is a local stdio server launched by `gflow mcp serve`. An MCP handshake or tools listing is not proof that Claude Code/Codex integration or permission handling is configured. Do not change global MCP configuration in a research task.

## Safety checklist

- GPU idle is not GPU authorization.
- Keep the configured allowlist unchanged and use one explicit host.
- Never affect another user's process or GPU.
- Keep host and instance in every execution record.
- Preserve state, logs and runner evidence.
- Treat unknown state as fail-closed and ask for human review.
- Do not describe exclusive scheduling as kernel-level isolation.
