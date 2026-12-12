# gflow Research.2 User-Level Operations

This runbook covers the published Research.2 user-owned services and verified
Process executor. Local and remote schedulers are independent. It does not
enable linger, change GPU/CUDA settings, or claim unattended research.

## Build and isolated install

```bash
cargo build --locked --release
```

Use a user-owned install directory and an explicit gflow configuration. Do not
overwrite another gflow installation. Verify the config's state, data, runtime,
and log directories before starting.

For an isolated build, use the released source commit and install only into a
user-owned location:

```bash
git checkout 1e4d262da3dd0b79f4a8bd97a71dff2a4d83ccb9
cargo build --locked --release
install -Dm755 target/release/gflow "$HOME/.local/bin/gflow"
```

Do not install into a shared system directory without separate authorization.

## Candidate start and checks

When a user systemd manager is available:

```bash
gflowd service install --gpus <authorized-indices>
gflowd status
```

The generated unit runs `gflowd supervise`, not a second independent daemon. It
uses bounded service restart limits, `KillMode=process`, and calls the existing
explicit stop protocol from `ExecStop`. On replacement, the supervisor adopts
only a daemon whose lock, PID, process group, and start time all match. The
unit was tested only as an isolated temporary user service; do not treat this
as logout, reboot, GPU, or autonomous-research validation.

The verified fallback remains a foreground `gflowd supervise` process started
with a unique test configuration. tmux can detach that process from a terminal,
but tmux hosting is not equivalent to verified logout, boot, or supervisor
failure persistence.

For a remote host, copy the same user-owned binary and a host-local config,
select only explicitly authorized GPU indices, and run an independent
scheduler. This fork does not provide a central cross-host queue.

## Daily use

Use the normal CLI for submission, queue/status queries, and logs. Recovery
evidence is stored as `gflowd-recovery.jsonl` under gflow's persistent data log
directory. Never resubmit a job whose state is unknown; inspect durable results
and recovery evidence first.

The verified process-executor workflow is:

```bash
gflowd supervise --config "$GFLOW_CONFIG" --gpus 0 --restart-delay-secs 5
gbatch --gpus 1 --name <name> --conda-env <env> <command> <args...>
gqueue
gjob show <job_id>
gjob log <job_id>
gcancel <job_id>
```

Pass the executable and its arguments separately. A single quoted command
string is treated as one executable path by the process runner. Use `--shared`
only for experiments that explicitly permit sharing, and keep the allowlist
narrower than the host's total GPUs whenever possible.

The built-in dashboard is served at `http://<host>:<port>/ui`; the daemon also
exposes `/status`, `/health`, `/info`, `/jobs`, `/events`, `/stats`, and
`/metrics`. These interfaces are operator tools, not an access-control
boundary.

For an SSH-only host, forward the configured daemon port:

```bash
ssh -N -L 59000:127.0.0.1:59000 <user>@<host>
```

Replace `59000` with the configured port. This forwards one independent
scheduler and does not create multi-host placement.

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

- SSH disconnect independence was verified for the accepted remote Research.2
  deployment; terminal/logout independence remains untested.
- Last-login persistence requires linger or equivalent user-manager policy; it
  was not changed and is not verified.
- Host reboot/power-loss recovery was not performed. Running computation cannot
  resume without experiment checkpointing.
- Under the verified Stage A.2 unit, an unexpected supervisor failure preserves
  the separately locked daemon and durable runners. An explicit service stop
  remains terminating by design. If lock or process identity is ambiguous,
  recovery fails closed and requires operator inspection.
- GPU execution and resource release were verified in bounded supervised
  acceptance; unattended GPU persistence and host reboot recovery remain
  untested.

## Final CPU safety boundary

Before a GPU acceptance, verify that the adopted daemon's instance binding
matches the supervisor configuration. The binding covers the XDG instance
directories, config sources, relevant `GFLOW_*` environment, and explicit GPU
or executor overrides; a mismatch is not recoverable by manual resubmission.
Forced adopted-daemon termination re-checks PID/PGID/start-time identity and
reports failed signals. The final CPU gate passed isolated systemd cancel,
timeout, explicit stop, post-adoption crash recovery, bounded nested retries,
and completion persistence. This is still supervised CPU evidence, not an
autonomous or real-GPU production approval.

## Rollback

Stop the candidate through `gflowd stop`, remove only the candidate user unit if
one was installed, and retain gflow state and log directories. Revert the R05
commits to restore the previous service generator; do not delete job state or
recovery evidence as a substitute for rollback.

Before rollback, capture `gflowd status`, `gqueue -a`, `gjob show`, `gjob log`,
and the recovery log. If ownership or process identity is unknown, stop
destructive maintenance and inspect the lock/identity files; never remove a
lock or resubmit an uncertain job by guesswork.

## Release boundary

This runbook documents supervised use only. It does not authorize formal
installation, linger, reboot, power-loss recovery, native tmux recovery,
system-level GPU isolation, or unattended research.

## Stage A validation update

The host user manager is available through the approved external execution
path, but not from the Codex sandbox. An isolated linked service was tested and
removed. Service restart was healthy, while systemd's default cgroup cleanup
terminated in-flight daemon children after supervisor failure. Treat service
failure with a Running job as potentially destructive and require operator
review; see `GFLOW_STAGE_A_PRODUCTION_ENVIRONMENT_VALIDATION_REPORT.md`.
