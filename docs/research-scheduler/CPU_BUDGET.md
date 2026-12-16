# CPU scheduling and host metrics

This feature requires a matching GFlow daemon and client build. Set a positive logical CPU budget in the daemon's existing configuration. The following example assigns 32 logical CPUs to one scheduler instance.

```toml
[daemon]
cpu_budget = 32
```

Choose a budget within the host allocation for this instance. Omitting the setting leaves CPU admission uncapped. A value of zero is invalid. The daemon reads this setting at startup. Changing the file alone does not update a running instance.

## Request CPUs

```bash
gbatch --config "$GFLOW_CONFIG" --cpus 16 --gpus 0 --memory 32G python preprocess.py
gbatch --config "$GFLOW_CONFIG" --cpus 8 --gpus 1 --memory 64G python train.py
```

The CLI accepts `# GFLOW --cpus 8` in a job script. A command-line value takes precedence. HTTP and MCP job submissions use the integer field `cpus`. Each array element and parameter combination requests its own CPUs. Old jobs and requests with no CPU count default to one. Retries and redos retain the request.

The scheduler counts requested CPUs for all running jobs, including GPU jobs. A request above the configured budget is rejected on submission. A request that fits the budget but exceeds the remaining balance waits with reason `WaitingForCpu`. Smaller jobs can use the remaining slots. Running jobs keep their allocation if a later restart reduces the budget. Existing queued jobs larger than the new budget will remain waiting until they can fit.

This is admission control only. Set worker counts and thread pools in your application to match the request. GFlow does not pin cores, enforce thread limits, or charge external processes to the budget.

## Read the dashboard

The dashboard refreshes host and queue data from `GET /resources` about every five seconds. Host CPU is the busy share of Linux CPU ticks over a 300 ms sample, excluding idle and I/O wait. Host RAM uses MemTotal minus MemAvailable. Both include other users. Missing host samples display as N/A.

CPU requests shows the sum of running jobs' requests and the configured budget. The Queue tab lists all queued jobs in scheduler review order, followed by jobs waiting on a dependency or start time. Wait time is elapsed time since submission. Actual start order can change as priorities, dependencies, and resource availability change. RAM and per-GPU VRAM are job requests. A dash indicates no explicit request.
