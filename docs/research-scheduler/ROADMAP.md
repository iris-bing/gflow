# Reliability Roadmap

| ID | Work | Status |
|---|---|---|
| R01-Q | Queue progression and GPU availability reconciliation | ACCEPTED (CPU/unit boundary) |
| R01-L | Independent normal-operation terminal-state bug | NOT REPRODUCED; watch |
| R02 | Normal daemon restart recovery | ACCEPTED (Level 0, verified direct/process CPU-only scope) |
| R03 | Unexpected daemon failure recovery | ACCEPTED (Level 0, verified manual-restart direct/process CPU-only scope) |
| R04 | Safe automatic/stale-instance recovery | ACCEPTED (direct/process, CPU-only bounded scope) |
| R05 | Production daemon persistence | ACCEPTED within supervised user-service scope; logout/reboot not verified |

R01-Q acceptance does not imply recovery, persistence, or unattended research
readiness. Research.2 deployments are independent and supervised; the
independent remote CPU-only agent handoff is accepted within that scope. The
historical Job 16 supervisor-hosting provenance remains UNKNOWN — a documented
non-blocking limitation, not a claim of current service inconsistency.

## Next development cycle · 2026-12-16

The first release candidate for runtime management must address R06-A and
R06-B together. Both have [local candidates](R06_LOCAL_VALIDATION.md). Neither has passed release acceptance.
See the [implementation handoff](R06_RUNTIME_HANDOFF.md) and
[reliability tracker](RELIABILITY_TRACKER.md#r06--inference-shutdown-and-gpu-release).

| Priority | Work | Responsible component | Decision |
|---|---|---|---|
| P0 · R06-A | Bound vLLM shutdown and preserve results and exit evidence | Optional vLLM adapter and process executor | Local adapter under test |
| P0 · R06-B | Verify owned process exit and GPU release before reallocation | Process executor and scheduler | Partial simulation coverage |
| P1 | Account for compilation threads and host memory, isolate cache directories by job and runtime version | Runtime environment | Follow P0, keep caches private |
| P2 | Evaluate reuse of FlashInfer, Triton and PyTorch compilation artifacts across jobs | Runtime environment and experiment owner | Disabled pending reproducibility and isolation review |
| P3 | Report startup, inference and shutdown timings and tuning guidance | Dashboard and optional adapters | Follow validated measurements |

CPU admission and resource views are a separate integration candidate.
Their tests do not establish GPU release safety. Cache reuse is independent
of shutdown and must stay off during P0 validation.
