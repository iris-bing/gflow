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
