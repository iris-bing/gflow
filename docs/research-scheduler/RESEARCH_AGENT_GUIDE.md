# Research Agent Guide for gflow v0.4.19-research.2

This guide is for a Claude Code or Codex session that did not participate in gflow development. It documents supervised execution only and does not grant GPU permission.

## Discover and select a host

Read the user-provided resource configuration first and select exactly one Scheduler Host and Instance. Verify release, config path, endpoint, executor and allowlist with `gflowd status --config "$GFLOW_CONFIG"`, `curl -fsS "$GFLOW_ENDPOINT/info"`, and `gflowd --version`.

A GPU can be visible to NVML, available to the scheduler, and authorized for the experiment; these are different facts. Never infer authorization from availability. Local and remote schedulers are independent: there is no shared queue or automatic cross-host placement. For remote use, prefer the remote CLI through SSH; an HTTP tunnel does not provide remote filesystem semantics.

## Bind the scheduler and working directory

The CLI reads the selected host-local configuration. Pass the hidden global
`--config "$GFLOW_CONFIG"` option before the subcommand for `gbatch`, `gqueue`,
`gjob` and `gcancel`; do not rely on a default config when more than one
Scheduler Host or Instance exists. The released CLI accepts the executable and
its arguments as separate trailing arguments.

`gbatch` records the submitting process's current working directory as the
job's run directory. These are separate bindings:

- script path: the absolute executable/script submitted to `gbatch`;
- working directory: the directory from which the submitting CLI is invoked;
- Python environment: the absolute interpreter or explicit `--conda-env` used
  by the job;
- result directory: an explicit path selected by the experiment and passed to
  the script.

Use a safe pattern like this, replacing placeholders with paths on the selected
host:

```bash
cd /absolute/experiment/workdir
gbatch --config "$GFLOW_CONFIG" --gpus 0 --name cpu-check \
  /absolute/experiment/scripts/run.sh
```

The script should select its result directory explicitly and use the intended
interpreter, for example:

```bash
#!/usr/bin/env bash
set -euo pipefail
cd /absolute/result/run-directory
exec /absolute/path/to/python /absolute/experiment/code/run.py \
  --output-dir /absolute/result/run-directory
```

For a remote scheduler, run both the submission and script on the remote host:

```bash
ssh <remote-host-alias> 'cd /absolute/experiment/workdir && \
  gbatch --config /absolute/path/to/remote-gflow.toml --gpus 0 \
  --name remote-cpu /absolute/experiment/scripts/run.sh'
```

This is a non-interactive SSH command pattern; existing evidence showed the
submitted job continues after the SSH command exits, subject to the host's
non-interactive PATH and service configuration. Verify the actual release,
config, endpoint, executor and allowlist on that host first. An SSH tunnel
forwards an endpoint only; it does not synchronize the script, working
directory, Python environment or result files.

## Submit executable scripts

Use an absolute script path, explicit working directory, Python executable, arguments, environment and time limit. A script should `cd` to its result directory and `exec` the absolute Python executable.

Example after selecting the intended working directory:
`gbatch --config "$GFLOW_CONFIG" --gpus 1 --time 00:30:00 --name experiment-7 /absolute/path/to/experiment.sh`.
For remote use, bind the remote config and working directory explicitly as in
the non-interactive SSH pattern above.

`--gpus N` requests N GPUs; it does not expand authorization or disable other GPUs. `--time` is a time limit, not a scientific-completion guarantee. `--conda-env` is explicit; do not assume an activated shell environment is inherited.

The Process executor treats one quoted command string as one executable path. That caused verified failed smoke attempts. Do not submit `"python train.py --arg value"` as one executable; use a script or an executable plus separate arguments.

## Track jobs and retrieve results

Persist the returned numeric Job ID together with Scheduler Host and Instance.
Use `gqueue --config "$GFLOW_CONFIG" -a`,
`gjob --config "$GFLOW_CONFIG" show JOB_ID`, and
`gjob --config "$GFLOW_CONFIG" log JOB_ID` against the selected scheduler.

Native states are `Queued`, `Hold`, `Running`, `Finished`, `Failed`, `Cancelled`, and `Timeout`. `Pending` is display vocabulary for queued work; `Unknown` is an external agent judgment when scheduler or durable evidence cannot establish state.

If a submission response is lost, do not submit again. Search the selected scheduler by host, instance, time window and unique job name, then inspect durable state and logs. If state remains uncertain, stop and request human judgment.

`gjob show` and `/jobs/{id}` expose command/script, working directory, requested GPUs, allocated GPU IDs, timestamps, runtime, state and reason where present. `gjob log` exposes captured output, not a guaranteed numeric exit-code field. Durable runner results record exit code for recovery, but current human-facing `gjob show` does not print a stable numeric exit-code field; do not invent one. The experiment owns metrics, checkpoints, result files and scientific validity.

## Cancellation and recovery

Use `gcancel --config "$GFLOW_CONFIG" JOB_ID`, then `gjob --config "$GFLOW_CONFIG" show JOB_ID` and `gjob --config "$GFLOW_CONFIG" log JOB_ID`. On `Failed`, `Cancelled`, `Timeout`, daemon unavailability or recovery, preserve the Job ID and evidence before retrying. Never automatically resubmit an unknown state. Do not start, stop or restart a formal scheduler, enable linger, delete a lock, expand GPU count or extend a budget without explicit human authorization.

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
