use anyhow::{anyhow, Result};
use clap_verbosity_flag::Verbosity;
use std::path::PathBuf;
use std::time::Duration;

/// Restart the daemon through the preserve-running-jobs handoff whenever the
/// hosting mode supports it. Explicit `gflowd stop` remains terminating.
pub async fn handle_restart(
    config_path: &Option<PathBuf>,
    daemon_overrides: super::super::cli::DaemonOverrideArgs,
    verbosity: Verbosity,
) -> Result<()> {
    if super::super::supervisor::supervisor_lock_held().unwrap_or(false) {
        if let Some(pid) = super::lifecycle::direct_daemon_pid() {
            super::super::supervisor::request_restart(pid)?;
            println!("gflowd restart handoff requested from supervisor.");
            return Ok(());
        }
    }
    // A systemd unit has no ExecReload contract in the generated service yet;
    // retain the documented stop/start semantics instead of pretending that a
    // service restart preserves runners.
    if super::systemd::unit_installed().unwrap_or(false)
        && super::systemd::is_active().unwrap_or(false)
    {
        super::down::handle_down().await?;
        return super::up::handle_up(config_path, daemon_overrides, verbosity).await;
    }

    if let Some(pid) = super::lifecycle::direct_daemon_pid() {
        return restart_direct(pid, config_path, daemon_overrides, verbosity).await;
    }

    if gflow::tmux::is_session_exist(super::TMUX_SESSION_NAME) {
        return super::reload::handle_reload(config_path, daemon_overrides, verbosity).await;
    }

    super::up::handle_up(config_path, daemon_overrides, verbosity).await
}

async fn restart_direct(
    pid: u32,
    config_path: &Option<PathBuf>,
    daemon_overrides: super::super::cli::DaemonOverrideArgs,
    verbosity: Verbosity,
) -> Result<()> {
    if !super::lifecycle::verify_before_signal(pid) {
        return Err(anyhow!(
            "refusing to restart direct daemon: PID {} identity no longer matches",
            pid
        ));
    }

    // SIGUSR2 is the daemon's documented handoff signal. It saves state and
    // deliberately leaves managed runners alive for the replacement daemon.
    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGUSR2) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error().into());
    }

    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    while super::lifecycle::daemon_lock_held() && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    if super::lifecycle::daemon_lock_held() {
        return Err(anyhow!(
            "direct daemon PID {} did not exit after restart handoff; refusing replacement",
            pid
        ));
    }

    super::up::handle_up(config_path, daemon_overrides, verbosity).await
}
