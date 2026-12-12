# Research Agent Reference Examples

Examples use released interfaces and existing runtime evidence. Each example is labelled by evidence level.

## Local CPU — Runtime Verified

Create an executable script that prints a result, then run `gbatch --gpus 0 --name local-cpu /absolute/path/to/cpu-experiment.sh`, followed by `gjob show JOB_ID` and `gjob log JOB_ID`.

## Local GPU — Runtime Verified

`gbatch --gpus 1 --time 00:05:00 --name local-gpu /absolute/path/to/verified-cuda-script.sh`

The accepted local deployment used its explicit allowlist. This example still requires separate authorization.

## Remote CPU/GPU — Runtime Verified

`ssh <remote-host-alias> 'gbatch --gpus 0 --name remote-cpu /absolute/path/to/script.sh'`

`ssh <remote-host-alias> 'gbatch --gpus 1 --time 00:05:00 --name remote-gpu /absolute/path/to/cuda-script.sh'`

Query in a separate connection with `ssh <remote-host-alias> 'gjob show JOB_ID'` and `ssh <remote-host-alias> 'gjob log JOB_ID'`.

## Cancellation — Runtime Verified

Run `gcancel JOB_ID`, then confirm with `gjob show JOB_ID`.

## Result retrieval — Illustrative / Not Executed here

After the job is terminal, verify a known result path with `test -f /absolute/result/run-directory/metrics.json && sha256sum /absolute/result/run-directory/metrics.json`.

GFlow does not synchronize code or result files; use a separately authorized transfer workflow.
