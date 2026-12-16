# R06 local validation

## R06-A · Opt-in shutdown experiment

The source-tree helper in [scripts/vllm_lifecycle.py](../../scripts/vllm_lifecycle.py)
targets Linux, vLLM 0.28.0 and one direct child owned by a synchronous
multiprocessing client. No daemon startup path imports the helper. It is
excluded from the binary distribution. No job is automatically wrapped.

The intended application shape is shown below. The application supplies
its own engine factory and output writer. Close and flush all files before
leaving the context. Set an independent job wall time in the scheduler.

```python
from vllm_lifecycle import managed_vllm

with managed_vllm(create_engine, timeout=grace_seconds) as engine:
    generate_and_flush(engine)
```

The helper checks the worker handle, parent PID and Linux process birth
time before calling shutdown. It passes a cooperative deadline to the
client and uses the remaining time for join. A nonzero exit, a surviving
worker or an unverified identity prevents a successful close. An application
error stays primary when close also fails. The helper does not install
signal handlers. It cannot interrupt a blocked native shutdown, recover
an incomplete factory, or prove device release. It sends no direct OS
signals. A verified executor fallback and a real vLLM compatibility test
remain open before enabling this on research jobs.

Run from the repository root with Python 3 on Linux.

```sh
python3 -B tests/test_vllm_lifecycle.py -v
```

The fixture uses a mock client and real processes. The baseline parent
writes and syncs a small output and exits zero while the worker remains
alive. The harness then releases the worker. With explicit shutdown the
worker exits before the engine parent and the output digest matches.
This demonstrates a possible lifecycle gap. It does not diagnose the
historical vLLM timeouts.

## R06-B · Device-local query failures

The two-device regression fixture injects a failed compute-process query
for GPU 0 with a complete, matching device inventory. With the previous
global error policy, the healthy GPU also became unavailable. The new
assertion failed while 431 existing library tests passed. The candidate
allows GPU 1 to progress, keeps GPU 0 blocked during the failed query
and while its observed PID count falls from two to one, then admits one
successor on the empty sample. Repeated empty samples cannot dispatch
the running successor again.

This narrows the historical F-001 global process-query rule. Missing
inventory, lookup failure, missing or duplicate managed UUIDs, and index
mismatches still block all new GPU placement. With verified identities,
a process-query failure blocks new assignments to that device, including
shared assignments. This policy change needs independent review before
release. It does not prove ownership or the absence of surviving workers.

## Local results and outstanding work

Base `c404005`, handoff `8d3cb80`, adapter `47a3284`, GPU fix `9e20a59`.

- Web production build passed with frozen dependencies.
- Eight Python tests passed on Linux with a mock client and real child processes.
- All 432 Rust library tests passed with `cargo test --locked --offline --lib`.
- Formatting and whitespace checks passed. No model, physical GPU or
  production scheduler was used for acceptance.

Next, verify independent cancellation and escalation deadlines, durable
cleanup across daemon recovery, ambiguous identity and shared-device
attribution. A successful observation of an empty GPU alone cannot prove
that a surviving worker will never reacquire it. A fresh authorized GPU
smoke test, independent review and rollback rehearsal are still required.

For local rollback omit the opt-in helper from the workload and revert
the GPU fix in an isolated checkout to restore global query blocking.
No deployed state was changed.
