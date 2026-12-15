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

## ACC-E2 follow-up

[Exact synthetic test](acc_e2.py) uses bounded dyadic inputs and rejects any nonzero error. Job 9 passed 256 comparisons and all controls. The native Codex submitter wrote the recovery row during execution. Claude Code recovered the completed job without resubmission. Job completion preceded submitter exit, leaving live handoff unverified. See the [targeted review](GFLOW_RESEARCH_WORKFLOW_ACCEPTANCE.md#targeted-correction-2026-12-14-local-time).

## ACC-E3 supervised remote follow-up

[The frozen remote test](acc_e3.py) reached 65,536 exact products. Remote Job 17 used one GPU for 48.298 seconds. Host observations matched the payload in 26 samples. Desktop Codex verified the saved matrix independently. Fresh Claude Code recovered the completed job over SSH without resubmission. The revised supervised scope passed. The original live post-exit condition remains unverified. See the [acceptance report](GFLOW_RESEARCH_WORKFLOW_ACCEPTANCE.md).
