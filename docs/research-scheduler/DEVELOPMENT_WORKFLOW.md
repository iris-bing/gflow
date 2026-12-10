# Development Workflow

Each reliability change follows:

`Reproduce → Root Cause → Minimal Fix → Validate → Review → Freeze`

CPU-only/unit tests are preferred. Real GPU testing requires a new explicit
budget and an allowlisted device; previous GPU budgets are not inherited by
this repository.

Every accepted fix records the baseline commit, fix commit, regression tests,
review result, acceptance decision, and rollback method.

