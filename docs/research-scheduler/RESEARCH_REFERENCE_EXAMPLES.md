# Research Agent Reference Examples

Examples use released interfaces and existing runtime evidence. Each example is labelled by evidence level.

## Local CPU — Workflow Verified; paths illustrative

Create an executable script that prints a result, change to its intended run directory, then run `gbatch --config "$GFLOW_CONFIG" --gpus 0 --name local-cpu /absolute/path/to/cpu-experiment.sh`, followed by `gjob --config "$GFLOW_CONFIG" show JOB_ID` and `gjob --config "$GFLOW_CONFIG" log JOB_ID`. The workflow was exercised; the paths and Job ID here are illustrative.

## Local GPU — Workflow Verified; authorization required

`gbatch --config "$GFLOW_CONFIG" --gpus 1 --time 00:05:00 --name local-gpu /absolute/path/to/verified-cuda-script.sh`

The accepted local deployment used its explicit allowlist. This example still
requires separate authorization and is not a request to run a GPU job.

## Remote CPU/GPU — Workflow Verified; host paths illustrative

`ssh <remote-host-alias> 'cd /absolute/experiment/workdir && gbatch --config /absolute/path/to/remote-gflow.toml --gpus 0 --name remote-cpu /absolute/path/to/script.sh'`

`ssh <remote-host-alias> 'cd /absolute/experiment/workdir && gbatch --config /absolute/path/to/remote-gflow.toml --gpus 1 --time 00:05:00 --name remote-gpu /absolute/path/to/cuda-script.sh'`

Query in a separate connection with `ssh <remote-host-alias> 'gjob --config /absolute/path/to/remote-gflow.toml show JOB_ID'` and `ssh <remote-host-alias> 'gjob --config /absolute/path/to/remote-gflow.toml log JOB_ID'`. The remote CPU/GPU workflows were exercised, but these exact placeholder commands are illustrative.

## Cancellation — Workflow Verified

Run `gcancel --config "$GFLOW_CONFIG" JOB_ID`, then confirm with `gjob --config "$GFLOW_CONFIG" show JOB_ID`.

## Result retrieval — Illustrative / Not Executed here

After the job is terminal, verify a known result path with `test -f /absolute/result/run-directory/metrics.json && sha256sum /absolute/result/run-directory/metrics.json`.

GFlow does not synchronize code or result files; use a separately authorized transfer workflow.
