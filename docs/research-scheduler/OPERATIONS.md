# gflow User-Level Operations

This runbook covers the R05 candidate hosting mode. It is limited to user-owned
services and the verified direct/process executor. It does not install a system
service, enable linger, change GPU/CUDA settings, or start formal production.

## Build and isolated install

```bash
cargo build --locked --release
```

Use a user-owned install directory and an explicit gflow configuration. Do not
overwrite another gflow installation. Verify the config's state, data, runtime,
and log directories before starting.

## Candidate start and checks

When a user systemd manager is available:

```bash
gflowd service install --gpus <authorized-indices>
gflowd status
```

The generated unit runs `gflowd supervise`, not a second independent daemon. It
uses bounded service restart limits and calls the existing explicit stop
protocol from `ExecStop`. The unit was not installed in R05 because
`systemctl --user` returned `Operation not permitted`.

The verified fallback remains a foreground `gflowd supervise` process started
with a unique test configuration. tmux can detach that process from a terminal,
but tmux hosting is not equivalent to verified logout, boot, or supervisor
failure persistence.

## Daily use

Use the normal CLI for submission, queue/status queries, and logs. Recovery
evidence is stored as `gflowd-recovery.jsonl` under gflow's persistent data log
directory. Never resubmit a job whose state is unknown; inspect durable results
and recovery evidence first.

## Maintenance and stop

For a lossless daemon maintenance handoff, use:

```bash
gflowd restart
```

This differs from `systemctl --user restart gflowd.service`, which is a
service-level restart and is not accepted as a lossless running-job operation.
Use `gflowd stop` for an intentional stop. It is terminal and must not trigger
automatic replacement. A crash-loop reaching the bounded retry limit requires
operator inspection; do not increase the limit blindly.

## Persistence limitations

- Terminal closure and SSH disconnect were not re-tested in R05.
- Last-login persistence requires linger or equivalent user-manager policy; it
  was not changed and is not verified.
- Host reboot/power-loss recovery was not performed. Running computation cannot
  resume without experiment checkpointing.
- Systemd cgroup behavior for daemon children and durable runners was not
  executed because the user manager denied access. Treat service-level stop or
  restart as potentially destructive to running jobs.
- Real GPU persistence is reserved for final production acceptance.

## Rollback

Stop the candidate through `gflowd stop`, remove only the candidate user unit if
one was installed, and retain gflow state and log directories. Revert the R05
commits to restore the previous service generator; do not delete job state or
recovery evidence as a substitute for rollback.

## Stage A validation update

The host user manager is available through the approved external execution
path, but not from the Codex sandbox. An isolated linked service was tested and
removed. Service restart was healthy, while systemd's default cgroup cleanup
terminated in-flight daemon children after supervisor failure. Treat service
failure with a Running job as potentially destructive and require operator
review; see `GFLOW_STAGE_A_PRODUCTION_ENVIRONMENT_VALIDATION_REPORT.md`.
