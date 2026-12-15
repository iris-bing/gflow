# GFlow Research Workflow — Integration & Acceptance

Date: 2026-12-14
Release under test: Research.2 (`1e4d262da3dd0b79f4a8bd97a71dff2a4d83ccb9`)

## Decision

**NO-GO for complete GPU workflow acceptance.** Local runtime execution was
verified within the authorized supervised scope, but the preregistered ACC-E1
acceptance gate was not met. Remote GPU acceptance, Claude Code continuation,
full MCP integration and unattended research remain **NOT VERIFIED**.

## Scope and safety

One local RTX 3060 job was authorized, with a five-minute per-job limit and a
15 GPU-minute cumulative budget. One job was submitted; no remote GPU, paid
API, large model, production service, scheduler configuration, source code or
Mojito change was made. The observed runtime was about 8 seconds, well within
the budget. No second GPU job was submitted.

## Evidence summary

- Scheduler-local Job 8 reached `Finished (CD)`.
- Requested and allocated GPUs were `1/1`; the scheduler recorded GPU index 0
  and the result named an RTX 3060.
- The runner exit code recorded by the daemon was 0.
- The result artifact checksum was
  `d67586858c8f00f6d955f5eb4d3b6729f6d51865664e3464487309ba4011b740`.
- Post-completion checks showed the allocation released and no compute process.
- No host-side GPU process sample was captured during execution. This leaves
  the preregistered physical-observation gate unmet.

## Acceptance findings

ACC-E1 preregistered both `torch.allclose(rtol=1e-5, atol=1e-4)` and a
separate maximum-absolute-error bound of `<= 0.0001`. The recorded result had
`passed=true` for the relative-tolerance test but a maximum absolute error of
`360448.0`; therefore the separate P1 bound is refuted. The result is not
scientific evidence for an external claim.

A fresh Codex Agent A session could not submit because its nested sandbox
failed while creating a log on a read-only filesystem. The authorized operator
performed the single submission, and this is recorded as an operator fallback,
not as Agent A execution. A fresh Codex Agent B session recovered Job 8 from
the Notebook run record and durable scheduler records without resubmitting,
cancelling or rerunning it. This demonstrates same-client record recovery, not
cross-client Claude handoff. Claude Code discovery produced no usable
transcript, so Claude continuation is not verified.

Previously accepted GFlow evidence covers cancellation, timeout, durable logs,
SSH reconnection and fail-closed unknown state; no new failure/cancel/timeout
jobs were created in this acceptance.

## Supported scope

The evidence supports supervised local GFlow runtime execution and
same-client recovery from durable records. It does not support remote GPU
handoff, independent Claude execution, complete MCP Agent integration,
unattended research, or a scientific correctness claim.

## Reproduction record

The experiment design and preregistered decision rule are retained in the local
acceptance evidence. The public materials intentionally omit private host
paths, GPU UUIDs, raw logs, credentials and private resource configuration.
