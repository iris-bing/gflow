//! Minimal, bounded supervisor for the direct daemon hosting mode.
//!
//! The supervisor owns no scheduler state. It only owns a separate flock,
//! launches the existing direct daemon, waits for that exact child, and starts
//! a replacement after an unexpected exit. Durable runner adoption remains the
//! daemon's R03 responsibility.

use anyhow::{bail, Context, Result};
use clap_verbosity_flag::Verbosity;
use serde_json::json;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::unix::io::AsRawFd;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use super::cli::DaemonOverrideArgs;
use super::commands::lifecycle;
use super::commands::{daemon_start_args, DaemonStartOptions};

pub(crate) const DEFAULT_MAX_RESTARTS: u32 = 3;
pub(crate) const DEFAULT_RESTART_DELAY_SECS: u64 = 1;

fn lock_path() -> Result<PathBuf> {
    Ok(gflow::paths::get_runtime_dir()?.join("gflowd-supervisor.lock"))
}

fn stop_path() -> Result<PathBuf> {
    Ok(gflow::paths::get_runtime_dir()?.join("gflowd-supervisor.stop"))
}

fn evidence_path() -> Result<PathBuf> {
    Ok(gflow::paths::get_data_dir()?.join("logs/gflowd-recovery.jsonl"))
}

fn acquire_lock() -> Result<Option<File>> {
    let path = lock_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&path)
        .with_context(|| format!("failed to open supervisor lock {}", path.display()))?;
    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if rc == 0 {
        return Ok(Some(file));
    }
    let error = std::io::Error::last_os_error();
    if error.raw_os_error() == Some(libc::EWOULDBLOCK) {
        return Ok(None);
    }
    Err(error).context("failed to acquire supervisor lock")
}

pub fn supervisor_lock_held() -> Result<bool> {
    Ok(acquire_lock()?.is_none())
}

pub fn request_stop(pid: Option<u32>) -> Result<()> {
    let path = stop_path()?;
    std::fs::write(&path, format!("requested-by={}\n", std::process::id()))?;
    let Some(pid) = pid else {
        return Ok(());
    };
    if !lifecycle::verify_before_signal(pid)? {
        bail!(
            "refusing to stop daemon PID {}: identity no longer matches",
            pid
        );
    }
    unsafe {
        let rc = libc::kill(pid as libc::pid_t, libc::SIGTERM);
        if rc != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
    }
    Ok(())
}

pub fn request_restart(pid: u32) -> Result<()> {
    if !lifecycle::verify_before_signal(pid)? {
        bail!(
            "refusing to restart daemon PID {}: identity no longer matches",
            pid
        );
    }
    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGUSR2) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

fn stop_requested() -> Result<bool> {
    Ok(stop_path()?.exists())
}

fn clear_stop_request() -> Result<()> {
    let path = stop_path()?;
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn record(event: &str, old_pid: Option<u32>, new_pid: Option<u32>, attempt: u32, reason: &str) {
    let Ok(path) = evidence_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let entry = json!({
        "event": event,
        "old_pid": old_pid,
        "new_pid": new_pid,
        "attempt": attempt,
        "reason": reason,
        "supervisor_pid": std::process::id(),
    });
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{entry}");
        let _ = file.sync_data();
    }
}

fn spawn_daemon(
    config_path: &Option<PathBuf>,
    overrides: &DaemonOverrideArgs,
    verbosity: Verbosity,
) -> Result<Child> {
    let options = DaemonStartOptions {
        config_path: config_path.as_deref(),
        gpus: overrides.gpus.as_deref(),
        gpu_allocation_strategy: overrides.gpu_allocation_strategy.as_deref(),
        gpu_poll_interval_secs: overrides.gpu_poll_interval_secs,
        verbosity,
    };
    let exe = crate::multicall::multicall_executable()
        .context("failed to resolve gflow binary for supervisor")?;
    let mut args = daemon_start_args(&options)?;
    args.push("--direct-internal".to_string());
    Command::new(exe)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("failed to spawn supervised gflowd")
}

enum ManagedDaemon {
    Child(Child),
    Adopted(lifecycle::DaemonIdentity),
}

impl ManagedDaemon {
    fn pid(&self) -> u32 {
        match self {
            Self::Child(child) => child.id(),
            Self::Adopted(identity) => identity.pid,
        }
    }

    fn try_wait(&mut self) -> Result<Option<()>> {
        match self {
            Self::Child(child) => Ok(child.try_wait()?.map(|_| ())),
            Self::Adopted(identity) => {
                if lifecycle::process_identity_matches(identity)? {
                    return Ok(None);
                }
                if lifecycle::daemon_lock_held()? {
                    bail!(
                        "adopted daemon PID {} identity changed while daemon lock remains held",
                        identity.pid
                    );
                }
                Ok(Some(()))
            }
        }
    }
}

fn spawn_or_adopt_daemon(
    config_path: &Option<PathBuf>,
    overrides: &DaemonOverrideArgs,
    verbosity: Verbosity,
    expected_binding: &str,
) -> Result<ManagedDaemon> {
    if lifecycle::daemon_lock_held()? {
        let Some(identity) = lifecycle::read_daemon_identity()? else {
            bail!("daemon lock is held but its identity is unavailable; refusing recovery");
        };
        if !lifecycle::process_identity_matches(&identity)? {
            bail!(
                "daemon lock identity for PID {} is not valid; refusing recovery",
                identity.pid
            );
        }
        if identity.instance_binding.as_deref() != Some(expected_binding) {
            bail!(
                "daemon lock identity binding does not match the supervisor configuration; refusing adoption"
            );
        }
        record(
            "daemon_adopted",
            None,
            Some(identity.pid),
            0,
            "existing verified daemon survived supervisor replacement",
        );
        return Ok(ManagedDaemon::Adopted(identity));
    }
    Ok(ManagedDaemon::Child(spawn_daemon(
        config_path,
        overrides,
        verbosity,
    )?))
}

async fn stop_child(child: &mut Child) {
    unsafe {
        libc::kill(child.id() as libc::pid_t, libc::SIGTERM);
    }
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        if child.try_wait().ok().flatten().is_some() {
            return;
        }
        if tokio::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

async fn stop_managed_daemon(daemon: &mut ManagedDaemon) -> Result<()> {
    match daemon {
        ManagedDaemon::Child(child) => {
            stop_child(child).await;
            Ok(())
        }
        ManagedDaemon::Adopted(identity) => {
            if !lifecycle::process_identity_matches(identity)? {
                bail!(
                    "refusing to stop adopted daemon PID {}: identity no longer matches",
                    identity.pid
                );
            }
            unsafe {
                let rc = libc::kill(identity.pid as libc::pid_t, libc::SIGTERM);
                if rc != 0 {
                    return Err(std::io::Error::last_os_error().into());
                }
            }
            let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
            while lifecycle::process_alive(identity.pid) && tokio::time::Instant::now() < deadline {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            if lifecycle::process_alive(identity.pid) {
                if !lifecycle::process_identity_matches(identity)? {
                    bail!(
                        "refusing to force-stop adopted daemon PID {}: identity changed",
                        identity.pid
                    );
                }
                unsafe {
                    let rc = libc::kill(identity.pid as libc::pid_t, libc::SIGKILL);
                    if rc != 0 {
                        return Err(std::io::Error::last_os_error().into());
                    }
                }
                if lifecycle::process_alive(identity.pid) {
                    bail!(
                        "adopted daemon PID {} remained alive after forced stop",
                        identity.pid
                    );
                }
            }
            Ok(())
        }
    }
}

pub async fn run(
    config_path: &Option<PathBuf>,
    overrides: DaemonOverrideArgs,
    verbosity: Verbosity,
    max_restarts: u32,
    restart_delay_secs: u64,
) -> Result<()> {
    if max_restarts == 0 {
        bail!("--max-restarts must be at least 1");
    }
    super::commands::validate_daemon_startup_config(
        config_path,
        &DaemonStartOptions {
            config_path: config_path.as_deref(),
            gpus: overrides.gpus.as_deref(),
            gpu_allocation_strategy: overrides.gpu_allocation_strategy.as_deref(),
            gpu_poll_interval_secs: overrides.gpu_poll_interval_secs,
            verbosity,
        },
    )?;
    let Some(_lock) = acquire_lock()? else {
        bail!("another gflowd supervisor is already running");
    };
    clear_stop_request()?;
    let expected_binding = lifecycle::instance_binding(
        config_path.as_deref(),
        overrides.gpus.as_deref(),
        overrides.gpu_allocation_strategy.as_deref(),
        overrides.gpu_poll_interval_secs,
    )?;

    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    let mut interrupt = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?;
    let mut restarts = 0;
    let mut daemon = spawn_or_adopt_daemon(config_path, &overrides, verbosity, &expected_binding)?;
    if let ManagedDaemon::Child(child) = &daemon {
        record("daemon_started", None, Some(child.id()), 0, "initial");
    }

    loop {
        tokio::select! {
            _ = term.recv() => {
                record("explicit_stop", Some(daemon.pid()), None, restarts, "supervisor signal");
                stop_managed_daemon(&mut daemon).await?;
                clear_stop_request()?;
                return Ok(());
            }
            _ = interrupt.recv() => {
                record("explicit_stop", Some(daemon.pid()), None, restarts, "supervisor interrupt");
                stop_managed_daemon(&mut daemon).await?;
                clear_stop_request()?;
                return Ok(());
            }
            _ = tokio::time::sleep(Duration::from_millis(100)) => {}
        }

        let Some(_status) = daemon.try_wait()? else {
            continue;
        };
        let old_pid = daemon.pid();
        if stop_requested()? {
            record(
                "explicit_stop",
                Some(old_pid),
                None,
                restarts,
                "operator request",
            );
            clear_stop_request()?;
            return Ok(());
        }
        if lifecycle::daemon_lock_held()? {
            record(
                "recovery_blocked",
                Some(old_pid),
                None,
                restarts,
                "daemon lock still held",
            );
            bail!("supervised daemon exited but its daemon lock is still held; refusing recovery");
        }
        if restarts >= max_restarts {
            record(
                "recovery_exhausted",
                Some(old_pid),
                None,
                restarts,
                "restart limit reached",
            );
            bail!("gflowd supervisor restart limit reached after daemon exit");
        }
        restarts += 1;
        record(
            "recovery_attempt",
            Some(old_pid),
            None,
            restarts,
            "daemon exited unexpectedly",
        );
        tokio::select! {
            _ = term.recv() => {
                record("explicit_stop", Some(old_pid), None, restarts, "supervisor signal during recovery delay");
                clear_stop_request()?;
                return Ok(());
            }
            _ = interrupt.recv() => {
                record("explicit_stop", Some(old_pid), None, restarts, "supervisor interrupt during recovery delay");
                clear_stop_request()?;
                return Ok(());
            }
            _ = tokio::time::sleep(Duration::from_secs(restart_delay_secs)) => {}
        }
        if stop_requested()? {
            record(
                "explicit_stop",
                Some(old_pid),
                None,
                restarts,
                "operator request during recovery delay",
            );
            clear_stop_request()?;
            return Ok(());
        }
        if lifecycle::daemon_lock_held()? {
            record(
                "recovery_blocked",
                Some(old_pid),
                None,
                restarts,
                "daemon lock still held after recovery delay",
            );
            bail!("gflowd supervisor recovery lock remained held after delay; refusing recovery");
        }
        daemon = ManagedDaemon::Child(spawn_daemon(config_path, &overrides, verbosity)?);
        record(
            "daemon_restarted",
            Some(old_pid),
            Some(daemon.pid()),
            restarts,
            "replacement started",
        );
    }
}
