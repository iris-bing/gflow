# Acceptance Criteria

R01 is accepted only when:

- normal completion reaches `Finished` with the real exit result;
- non-zero exit reaches `Failed` with the real exit result;
- a released GPU can start the next queued job without an unrelated event;
- resources are not released before completion and are not allocated twice;
- completion handling is idempotent;
- existing process and tmux executor tests remain green;
- an independent review confirms the patch does not broaden GPU access.

R01 acceptance does not imply daemon restart, crash recovery, persistence, or
unattended research readiness.

