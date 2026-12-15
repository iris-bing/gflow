# ACC-E1 Public Acceptance Summary

ACC-E1 was a deterministic 256x256 float32 CPU/GPU matrix comparison using
the existing approved Python environment and one GFlow allocation. The test
was preregistered before execution.

| Item | Observation |
|---|---|
| Scheduler job | Job 8, `Finished (CD)` |
| GPU request/allocation | `1/1`, scheduler GPU index 0 |
| Runner exit code | 0 |
| Runtime | About 8 seconds; five-minute limit |
| `torch.allclose` | `true` at registered `rtol=1e-5`, `atol=1e-4` |
| Maximum absolute error | `360448.0` |
| Registered absolute bound | `<= 0.0001` — not met |
| Physical GPU observation | No contemporaneous host process sample — not verified |
| Artifact checksum | `d67586858c8f00f6d955f5eb4d3b6729f6d51865664e3464487309ba4011b740` |

The allclose result does not override the separately registered absolute-error
bound. The acceptance result is therefore **NOT PASSED**. No external
scientific conclusion is drawn. The job was not duplicated and no additional
GPU job was submitted.
