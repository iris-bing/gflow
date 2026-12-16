# R06 development handoff · vLLM shutdown and GPU release

2026-12-16 · P0 · Planned for the supervised process executor

## First engineering task

Build a CPU-only reproducer with a parent, an engine child, a worker that
survives its parent, and a fake GPU process inventory. Write and flush a
small result, then delay shutdown. Capture the baseline before changing
the executor. Demonstrate whether the delay occurs in the application,
runner, process teardown, GPU observation or scheduler reconciliation.
Measure each transition independently. A timeout alone does not identify
the cause.

Start with `src/multicall/gflowd/executor.rs`, the recovery and terminal
paths in `scheduler_runtime/jobs.rs`, GPU observations in
`scheduler_runtime/gpu.rs`, and allocation in
`src/core/scheduler/scheduling.rs`. Keep the existing CPU budget and
resource views as a separately reviewable change. The current resource
patch supplies monitoring and admission control only.

## R06-A · Engine shutdown

- Provide an opt-in, version-checked vLLM adapter. Keep framework imports
  and shutdown calls outside the Rust scheduler. Use an explicit close
  path on success, errors and cancellation. Stop accepting work, finish
  output writes, close the engine and join workers within a bounded grace
  period. Make repeated close requests safe.
- Record the application result, worker and runner exit codes or signals,
  output digest, shutdown request and return, grace interval and any
  escalation. Preserve failure, timeout and cancellation outcomes through
  cleanup. Missing evidence must remain unknown. A successful write alone
  cannot establish success.
- Give cleanup one owner in the executor. After the grace period, use the
  existing termination path only for verified members of the job. Bound
  retries. Never infer permission to signal a process from a PID, account,
  command name or GPU assignment alone.

## R06-B · Process ownership and release

- Record the job attempt, runner identity, process start times, verified
  process group or containment scope, and allocated device UUIDs. Track all
  engine and worker processes per device, including multiple processes of
  the same user. Revalidate identity before each action. Refuse ambiguous
  ownership, PID reuse and changed device identity.
- Keep job outcome and allocation release separate. Retain the affected
  reservation while cleanup is pending or unknown. Require evidence that
  owned processes have exited and their per-device compute entries have
  disappeared from successful, matching NVML observations. Revalidate
  external occupancy and sharing policy before dispatch. A dashboard
  snapshot, an empty result after a failed query, or total VRAM alone
  cannot prove release.
- Preserve unrelated jobs, external processes and shared allocations.
  Never reset a GPU or terminate unrelated processes. Persist pending
  cleanup across daemon recovery, reconcile before reuse, and wake the
  queue exactly once when eligible. If proof is unavailable, expose the
  reason for operator review and continue on unaffected devices.
- Collect monotonic elapsed times and timestamped observations for the
  final write, close request, engine return, process exit, last positive
  and first confirmed absent GPU samples, scheduler terminal state and
  next dispatch. Report release as a sampling interval. Record sample
  gaps and query failures. Keep raw process and host evidence private.

## Required acceptance matrix

| Case | Pass condition |
|---|---|
| Normal exit and nonzero worker exit | Output digest matches, original outcome survives, no owned residuals. |
| Hung child, cancellation, timeout and duplicate close | Cleanup respects the configured deadline, escalation is bounded and restricted to verified members, outcome remains accurate. |
| External process, shared GPU, reused PID and multiple devices | No collateral signals. No premature dispatch on affected devices. Other eligible work progresses. |
| Missing NVML samples, changed UUID or lost ownership | Release remains unconfirmed and visible. No automatic reassignment on uncertain evidence. |
| Daemon recovery during cleanup | Reconcile without duplicate execution or lost reservations. A waiting successor starts once after confirmed release. |
| Compatibility and rollback | CPU-only jobs and non-vLLM workloads run without an adapter dependency. Old clients and persisted state are tested. Restore the previous build and configuration in isolation without losing pending cleanup evidence. |

Run local fixtures and regression tests first. Document the proposed grace
period and sampling cadence before a real test. Obtain explicit approval for
a fresh bounded GPU test on an authorized device. Use a new disposable job
and successor, never an existing research run. Compare baseline and candidate
on equivalent inputs. Archive sanitized evidence, including any uncertainty.
Incomplete evidence blocks acceptance. Deployment and publication require
separate owner approval.

## Follow-up ownership

Runtime environment work covers compilation limits, job-private paths and
version checks. Reusable compilation artifacts require separate testing
across cold/cold, cold/warm and warm/warm processes, output consistency,
cache integrity and rollback. Keep cross-job reuse off. The experiment
owner defines scientific equivalence. Model KV-cache policy, kernel
optimization and scientific validation stay with the inference stack and
experiment owners.
