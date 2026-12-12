# gflow Research.2 User-Level Operations

This runbook covers the published Research.2 user-owned services and verified
Process executor. Local and remote schedulers are independent. It does not
enable linger, change GPU/CUDA settings, or claim unattended research.

## Install the accepted release

Prefer the published Research.2 binary and verify its checksum before placing
it in a user-owned versioned directory. The accepted artifact is
`v0.4.19-research.2`, source/embedded commit
`1e4d262da3dd0b79f4a8bd97a71dff2a4d83ccb9`, with SHA-256
`93bf6fad1c724015127e70f5b6df045490dbc5995fd9e79c473d170180fff4f4`.
The release also publishes the [Build Manifest](https://github.com/iris-bing/gflow/releases/download/v0.4.19-research.2/BUILD_MANIFEST.txt).

## Source build (not release-artifact acceptance)

A source build must reproduce the verified Research.2 packaging sequence. The
Build Manifest records Bun 1.4.5, Rust 1.100.1 and Cargo 1.100.1:

```bash
cd web
bun install --frozen
bun run build
export CARGO_TARGET_DIR="/absolute/path/to/temporary-target-dir"
cargo build --locked --release
cargo build --locked --release --bin gflow
```

The frontend commands must run before the Rust build so `web/dist/` is embedded
in the binary. A locally rebuilt binary is not the accepted release artifact:
it does not inherit the published checksum or packaging acceptance unless that
exact build is separately verified.

For an isolated source build, use the released source commit and install only
into a user-owned location:

```bash
git checkout 1e4d262da3dd0b79f4a8bd97a71dff2a4d83ccb9
install -Dm755 "$CARGO_TARGET_DIR/release/gflow" "$HOME/.local/bin/gflow"
```

Run the verified `web` and `cargo` sequence above in the same shell before the
install command; `CARGO_TARGET_DIR` must retain the value used for the build.
Use a user-owned install directory and an explicit gflow configuration. Do not
overwrite another gflow installation. Verify the config's state, data, runtime,
and log directories before starting. Do not install into a shared system
directory without separate authorization.

## Administrator deployment and maintenance

The built-in systemd helper manages the fixed unit name `gflowd.service`.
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
The accepted remote deployment uses the deployment-specific unit name
`gflowd-research.service`, not the built-in helper's `gflowd.service`. Inspect
that host's verified deployment configuration before any service operation; do
not substitute `systemctl --user start|stop|restart gflowd.service` for the
remote unit or infer a unit name from the binary.

## Daily use for Research Agents

An existing formal systemd service already owns the supervisor. A Research
Agent must not start another supervisor or change service state without explicit
operator authorization. The accepted remote deployment uses
`gflowd-research.service`; the built-in helper's `gflowd.service` is a different
unit name.

Use the normal CLI for health checks, submission, queue/status queries, and
logs. Recovery evidence is stored as `gflowd-recovery.jsonl` under gflow's
persistent data log directory. Never resubmit a job whose state is unknown;
inspect durable results and recovery evidence first.

The verified process-executor workflow is:

```bash
gflowd status --config "$GFLOW_CONFIG"
curl -fsS "$GFLOW_ENDPOINT/health"
gbatch --config "$GFLOW_CONFIG" --gpus 1 --name <name> --conda-env <env> <command> <args...>
gqueue --config "$GFLOW_CONFIG"
gjob --config "$GFLOW_CONFIG" show <job_id>
gjob --config "$GFLOW_CONFIG" log <job_id>
gcancel --config "$GFLOW_CONFIG" <job_id>
```

Pass the executable and its arguments separately. A single quoted command
string is treated as one executable path by the process runner. Use `--shared`
only for experiments that explicitly permit sharing, and keep the allowlist
narrower than the host's total GPUs whenever possible.

`--config` is a global CLI option and must identify the selected host-local
configuration for each client command. The job run directory is taken from the
submitting process's current working directory; select that directory before
`gbatch` rather than assuming the script's directory or a result directory.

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
