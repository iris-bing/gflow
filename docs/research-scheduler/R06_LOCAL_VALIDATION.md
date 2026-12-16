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
