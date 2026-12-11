# R05 Production Daemon Persistence Design

## Intent

Provide a reproducible user-level hosting configuration for the existing R04
`gflowd supervise` process, so terminal and SSH lifetime are not the service
lifetime. Preserve R01–R04 job and recovery semantics without introducing a
second scheduler, queue, state store, or watchdog framework.

## Goals

- Generate a systemd user unit whose main process is `gflowd supervise`.
- Keep supervisor and daemon retry policies bounded and visible.
- Make service stop explicit and safe, with no unexpected restart.
- Keep state and recovery evidence in gflow's persistent data directory.
- Provide an operations runbook that distinguishes verified behavior from
  environment-dependent behavior.
- Validate the R04 stop/restart race and lifecycle behavior with CPU-only tests.

## Non-goals and safety boundaries

- No linger enablement, sudo, system service, PAM/logind change, reboot, GPU
  test, Mojito change, or formal production deployment.
- No automatic re-submission or adoption of a daemon whose identity is
  uncertain.
- No claim that a systemd service restart preserves running jobs; the verified
  lossless maintenance path remains `gflowd restart`.

## Approaches

1. Continue foreground `gflowd supervise`: simplest but does not survive the
   launching terminal or SSH session.
2. Host `gflowd supervise` in tmux: useful fallback where user systemd is not
   available, but it does not establish logout, boot, or supervisor-failure
   recovery guarantees.
3. Generate a systemd user unit for `gflowd supervise`: the selected approach
   because it is already supported by the official CLI path, has bounded
   service restart controls, and does not add a new runtime component. The
   current sandbox cannot access the user manager, so runtime service claims
   remain conditional until independently exercised.

## Design

`gflowd service install` will generate a unit whose `ExecStart` invokes the
current gflow binary with `gflowd supervise` and the selected daemon overrides.
The unit will use `Restart=on-failure`, a two-second delay, and systemd start
rate limits. `ExecStop` will call the existing explicit `gflowd stop` path so
the supervisor's stop request is honored. Unit text will state that service
restart is destructive to running jobs; lossless maintenance uses
`gflowd restart`.

The service layer will not attempt to attach to an already-running daemon
after supervisor failure. The existing daemon lock and supervisor lock remain
the authority; ambiguous ownership fails closed. Documentation will record
that systemd cgroup behavior, last logout, boot startup, and supervisor-failure
handoff require a user-manager environment and are not verified here.

## Acceptance shape

Static unit generation, command wiring, and CPU-only direct/process lifecycle
tests must pass. The final report may be `R05 PARTIALLY RESOLVED` when the
current user manager denies access, with exact unverified capabilities listed.
