# Research Scheduler Maintenance

This repository is the `iris-bing/gflow` maintenance fork of the official
[`AndPuQing/gflow`](https://github.com/AndPuQing/gflow) single-node GPU
scheduler.

The fork exists to maintain small, evidence-backed reliability fixes for
research workloads. Mojito remains a separate system: Mojito manages
research metadata and gflow manages GPU execution.

This directory records scope, provenance, reliability work, and public-safe
evidence. Private host details, credentials, GPU identifiers, raw logs, and
research data remain outside this repository.

Current status: Research.2 (`v0.4.19-research.2`) is published and accepted for
supervised use. Local and PSU remote deployments are independently accepted;
unattended research and Mojito integration remain outside this phase.
