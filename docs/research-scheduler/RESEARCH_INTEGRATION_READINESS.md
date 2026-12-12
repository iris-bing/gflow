# Research Integration Readiness

Date: 2026-12-11
Release: `v0.4.19-research.2`
Source commit: `1e4d262da3dd0b79f4a8bd97a71dff2a4d83ccb9`
Binary SHA-256: `93bf6fad1c724015127e70f5b6df045490dbc5995fd9e79c473d170180fff4f4`

## Decision

**DOCUMENTATION READY — INDEPENDENT AGENT HANDOFF PENDING**

The accepted scope is supervised research use. Local and remote deployments are separate single-host schedulers. This document does not claim unattended research, Mojito integration, or a global job identity.

## Responsibility boundary

Mojito owns research projects, knowledge, hypotheses, evidence and decisions. Claude Code/Codex owns reasoning, experiment code, submission, analysis and research records. GFlow owns execution, resource allocation, queueing, job identity, lifecycle, logs, cancellation, recovery and resource release. GFlow does not own scientific validity, Agent sessions, research memory or workflow orchestration.

## Evidence matrix

| Layer | Evidence | Status |
|---|---|---|
| Source implemented | R01–R05 reliability and F-001/F-002 safety changes at accepted source | Source Implemented |
| Release published | Research.2 tag, release assets and checksum | Release Published |
| Local deployment | User service, Process executor, allowlist `[0]`, loopback API | Local Deployed |
| Remote deployment | Independent user service, Process executor, allowlist `[2]`, loopback API | Remote Deployed |
| Runtime verified | Local G1–G4 and remote F1–F5 evidence | Runtime Verified |
| Agent integration | CLI and CPU-only MCP handshake/tools listing | Partially Verified |
| Claude/Codex end-to-end integration | No independent new-agent handoff yet | Not Tested |
| Mojito integration | Deliberately out of scope | Not Tested |
| Unattended research | Not supported by this review | Not Tested |

Read-only audit confirmed both formal services active and healthy, Research.2 checksums correct, local allowlist `[0]`, remote allowlist `[2]`, Process executor, loopback endpoints, independent histories and the existing remote research Python environment. No jobs were submitted in this audit and no GPU budget was consumed.

## Interface comparison

| Interface | Read-only | Mutations | Host selection | Verified boundary | Recommendation |
|---|---|---|---|---|---|
| CLI | Yes | Submit/status/log/cancel | Explicit host-local command or SSH | Local and remote runtime | Preferred |
| HTTP | Yes | API includes mutations | Endpoint selected explicitly | Dashboard/API runtime; not authorization | Diagnostics |
| MCP | Tools include read-only and mutation schemas | Caller must authorize mutations | Server runs on intended host | Handshake/tools listing verified; Agent integration not verified | Optional structured client |

MCP implementation, handshake and tools listing are not equivalent to Claude Code/Codex integration acceptance. No new MCP server or gateway was created.

## Known limitations and engineering issues

1. The Process executor requires an executable/script path. An inline quoted command string is treated as one executable path; two remote smoke attempts failed before the script-path smoke passed.
2. `gjob show` does not print a stable numeric exit-code field, although durable runner results record one and the event/API path can expose it. Agents must not invent an exit code.
3. Numeric Job IDs are scheduler-local and may be reused after state reset or restoration. External records must include Scheduler Host + Scheduler Instance + Job ID. GFlow does not currently provide a globally unique, permanent instance identifier.
4. An SSH tunnel forwards an endpoint but does not synchronize experiment code, working directories or result files. Remote CLI execution is the supported way to use remote filesystem semantics.
5. GPU exclusivity is scheduler-level allocation, not kernel-level isolation. External occupancy is sampled conservatively.
6. Unknown state is fail-closed. No automatic resubmission is safe without durable state and human review.
7. Direct-daemon stop and last-login/reboot persistence remain bounded supervised limitations.

No new P0 safety defect was found in this documentation audit. The above interface/documentation mismatches are P1 usability constraints, not reasons to alter production code in this phase.

## Independent-agent handoff plan

Provide a new session only `RESEARCH_AGENT_GUIDE.md`, the private resource configuration, an explicit experiment goal and an explicit resource budget. Do not provide the GFlow development conversation or hand-written rescue commands.

The session must independently: discover both resource entries; choose one host; verify release, endpoint, executor and allowlist; submit one authorized CPU job; obtain a real Job ID; query it through a separate connection; retrieve logs and a known result file; produce a trace containing host, instance, Job ID, command, resources, timestamps, state and evidence location; explain why `Finished` is not scientific validity; and stop without modifying services, Mojito, global MCP settings or GPU scope.

Acceptance is PASS only when all items are demonstrated. It must not submit a GPU job unless separate GPU authorization is supplied. This phase does not launch the handoff.

## Public/private split

Public files use placeholders and generic commands. Real paths, GPU identities, raw logs and private deployment reports remain in the local-only resource configuration and are not part of the public Git commit.
