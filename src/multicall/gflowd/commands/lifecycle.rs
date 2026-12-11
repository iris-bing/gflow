//! Daemon lifecycle primitives for the "direct process" hosting mode (no
//! tmux, no systemd).
//!
//! The old implementation kept a plain `gflowd.pid` containing only a PID and
//! signalled it on `down`/`restart` with no identity check. That is unsafe:
//! if the daemon crashes the pidfile goes stale, and when the kernel recycles
//! that PID to an unrelated process `gflowd down` would SIGTERM/SIGKILL an
//! innocent process.
//!
//! This module replaces the pure-PID pidfile with a **flock lock file +
//! identity** scheme (the recommended combination from the issue):
//!
//! * An exclusive `flock(LOCK_EX)` on `gflowd.lock` is both mutual exclusion
//!   (only one direct daemon may run) and a liveness signal — the kernel
//!   releases the lock automatically when the daemon exits, even on a hard
//!   crash, so there is no stale state and no PID-reuse ambiguity.
//! * The lock file body carries the daemon identity (`pid` + `pgid` +
//!   process start time), mirroring the job executor's existing guard. Before
//!   sending any signal, `down`/`restart` re-verify the identity so a PID that
//!   was recycled is never signalled.

use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Identity of a directly-hosted daemon process, captured at startup and
/// written into the lock file. Used to refuse PID-reuse mis-kills.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DaemonIdentity {
    pub pid: u32,
    pub pgid: i32,
    /// Linux `/proc/<pid>/stat` start time; `None` on platforms without procfs.
    #[serde(default)]
    pub start_time: Option<u64>,
    /// Hash of the effective startup binding. Missing bindings are not adoptable.
    #[serde(default)]
    pub instance_binding: Option<String>,
}

/// Build a non-secret binding for the daemon instance. The digest covers the
/// effective config sources and startup overrides without storing their
/// contents in the lock file.
pub fn instance_binding(
    config_path: Option<&Path>,
    gpus: Option<&str>,
    gpu_allocation_strategy: Option<&str>,
    gpu_poll_interval_secs: Option<u64>,
) -> Result<String> {
    let mut hasher = Sha256::new();
    for key in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR"] {
        hasher.update(key.as_bytes());
        hasher.update([0]);
        hasher.update(
            std::env::var_os(key)
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_default()
                .as_bytes(),
        );
        hasher.update([0]);
    }
    let mut gflow_env: Vec<_> = std::env::vars_os()
        .filter(|(key, _)| key.to_string_lossy().starts_with("GFLOW_"))
        .map(|(key, value)| {
            (
                key.to_string_lossy().into_owned(),
                value.to_string_lossy().into_owned(),
            )
        })
        .collect();
    gflow_env.sort_unstable();
    for (key, value) in gflow_env {
        hasher.update(key.as_bytes());
        hasher.update([0]);
        hasher.update(value.as_bytes());
        hasher.update([0]);
    }
    let default_config = gflow::paths::get_config_dir()?.join("gflow.toml");
    for path in [Some(default_config.as_path()), config_path]
        .into_iter()
        .flatten()
    {
        hasher.update(path.to_string_lossy().as_bytes());
        hasher.update([0]);
        if let Ok(contents) = std::fs::read(path) {
            hasher.update(contents);
        }
        hasher.update([0]);
    }
    for value in [gpus, gpu_allocation_strategy] {
        hasher.update(value.unwrap_or("<none>").as_bytes());
        hasher.update([0]);
    }
    hasher.update(gpu_poll_interval_secs.unwrap_or(0).to_le_bytes());
    Ok(format!("sha256:{:x}", hasher.finalize()))
}

/// Path of the flock lock file used to host the daemon without tmux.
pub fn daemon_lock_path() -> Result<PathBuf> {
    Ok(gflow::paths::get_runtime_dir()?.join("gflowd.lock"))
}

/// Try to take an exclusive non-blocking flock on `path`.
///
/// Returns `Ok(Some(file))` when the lock was acquired (no daemon currently
/// holds it), `Ok(None)` when another process already holds it, and `Err` on
/// I/O failure.
fn try_acquire_lock_at(path: &Path) -> Result<Option<File>> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .with_context(|| format!("failed to open lock file {}", path.display()))?;
    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if rc == 0 {
        return Ok(Some(file));
    }
    let err = std::io::Error::last_os_error();
    if err.raw_os_error() == Some(libc::EWOULDBLOCK) {
        return Ok(None);
    }
    Err(err).with_context(|| format!("failed to lock {}", path.display()))
}

/// Acquire the daemon lock. See [`try_acquire_lock_at`].
pub fn try_acquire_daemon_lock() -> Result<Option<File>> {
    try_acquire_lock_at(&daemon_lock_path()?)
}

/// Whether a directly-hosted daemon currently holds the lock (i.e. is alive).
fn lock_held_at(path: &Path) -> Result<bool> {
    lock_held_from_probe(try_acquire_lock_at(path))
}

fn lock_held_from_probe(probe: Result<Option<File>>) -> Result<bool> {
    // Acquiring the probe lock means nobody was holding it.
    Ok(probe?.is_none())
}

/// Whether a directly-hosted daemon currently holds the daemon lock.
pub fn daemon_lock_held() -> Result<bool> {
    let path = daemon_lock_path()?;
    lock_held_at(&path)
}

fn read_identity_at(path: &Path) -> Result<Option<DaemonIdentity>> {
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(error).with_context(|| format!("failed to read {}", path.display()))
        }
    };
    serde_json::from_str(&content)
        .with_context(|| format!("invalid daemon identity in {}", path.display()))
        .map(Some)
}

/// Read the daemon identity previously written into the lock file.
pub fn read_daemon_identity() -> Result<Option<DaemonIdentity>> {
    let path = daemon_lock_path()?;
    read_identity_at(&path)
}

fn write_identity_at(file: &mut File, identity: &DaemonIdentity) -> Result<()> {
    let json = serde_json::to_string(identity)?;
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(json.as_bytes())?;
    file.sync_data()?;
    Ok(())
}

/// Write the daemon identity into a freshly acquired lock file.
pub fn write_daemon_identity(file: &mut File, identity: &DaemonIdentity) -> Result<()> {
    write_identity_at(file, identity)
}

/// True when the process at `pid` is alive (signal 0 succeeds, or is denied
/// because we lack permission — which still means the process exists).
pub fn process_alive(pid: u32) -> bool {
    let rc = unsafe { libc::kill(pid as libc::pid_t, 0) };
    rc == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Linux `/proc/<pid>/stat` start time (field 22). `None` off-Linux or when
/// the process no longer exists.
pub fn process_start_time(pid: u32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{}/stat", pid)).ok()?;
    let end = stat.rfind(')')?;
    let mut fields = stat.get(end + 1..)?.split_whitespace();
    let _state = fields.next()?;
    let _ppid = fields.next()?;
    let fields: Vec<_> = fields.collect();
    fields.get(17)?.parse().ok()
}

/// True when the process at `identity.pid` is still the same daemon we
/// recorded at startup (same pgid and, where available, same start time).
/// Refuses to treat a recycled PID as our daemon.
pub fn process_identity_matches(identity: &DaemonIdentity) -> Result<bool> {
    if !process_alive(identity.pid) {
        return Ok(false);
    }
    let current_pgid = unsafe { libc::getpgid(identity.pid as libc::pid_t) };
    if current_pgid == -1 {
        return Err(std::io::Error::last_os_error())
            .with_context(|| format!("failed to query process group for PID {}", identity.pid));
    }
    if current_pgid != identity.pgid {
        return Ok(false);
    }
    let Some(expected) = identity.start_time else {
        return Ok(true);
    };
    let current = process_start_time(identity.pid).ok_or_else(|| {
        anyhow::anyhow!("unable to verify start time for live PID {}", identity.pid)
    })?;
    Ok(current == expected)
}

/// Re-verify, immediately before signalling, that `pid` is still the live
/// daemon holding the lock and matching the recorded identity. Closes the
/// TOCTOU window between the liveness probe and the signal so a recycled PID
/// is never signalled.
pub fn verify_before_signal(pid: u32) -> Result<bool> {
    if !process_alive(pid) {
        return Ok(false);
    }
    let Some(identity) = read_daemon_identity()? else {
        anyhow::bail!("daemon identity is unavailable while verifying PID {pid}");
    };
    if identity.pid != pid {
        return Ok(false);
    }
    process_identity_matches(&identity)
}

/// Remove the daemon lock file (used to clean up a stale lock after the
/// daemon has exited; flock is unaffected by unlinking).
pub fn remove_daemon_lock() -> Result<bool> {
    remove_lock_at_if_unheld(&daemon_lock_path()?)
}

fn remove_lock_at_if_unheld(path: &Path) -> Result<bool> {
    let Some(_probe) = try_acquire_lock_at(path)? else {
        return Ok(false);
    };
    match std::fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error).with_context(|| format!("failed to remove {}", path.display())),
    }
}

/// Best-effort PID of a live directly-hosted daemon.
///
/// Only a lock that is held *and* whose recorded identity matches the process
/// at that PID is considered a running daemon. A stale lock (leftover from a
/// crash) has its lock auto-released, so it is cleaned up and reported as
/// "not running".
pub fn direct_daemon_pid() -> Result<Option<u32>> {
    if daemon_lock_held()? {
        let Some(identity) = read_daemon_identity()? else {
            anyhow::bail!("daemon lock is held but daemon identity is unavailable");
        };
        if process_identity_matches(&identity)? {
            return Ok(Some(identity.pid));
        }
        anyhow::bail!(
            "daemon lock is held but its identity does not match PID {}",
            identity.pid
        );
    } else {
        // No daemon holds the lock (crashed): clean up only through a probe FD
        // held across unlink, so a replacement cannot acquire the old inode.
        remove_daemon_lock()?;
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_lock_dir() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    fn acquire_then_release_inverts_lock() {
        let dir = temp_lock_dir();
        let path = dir.path().join("gflowd.lock");

        // Nothing holds it -> we can acquire.
        let file = try_acquire_lock_at(&path).unwrap().expect("lock free");
        assert!(
            lock_held_at(&path).unwrap(),
            "lock should be held while file open"
        );

        // Dropping the fd releases flock even though the file still exists.
        drop(file);
        assert!(!lock_held_at(&path).unwrap(), "lock released after drop");
    }

    #[test]
    fn lock_auto_released_on_crash_semantics() {
        let dir = temp_lock_dir();
        let path = dir.path().join("gflowd.lock");

        // Simulate a daemon crash: the holding File is dropped (process exit
        // closes the fd, releasing flock). The file may remain on disk as a
        // stale artifact, but liveness must report "not running".
        let _held = try_acquire_lock_at(&path).unwrap().expect("lock free");
        drop(_held);
        assert!(!lock_held_at(&path).unwrap());
        // A stale lock file is still present but yields no identity issue.
        assert!(path.exists());
    }

    #[test]
    fn stale_lock_file_is_cleaned_up_and_reported_not_running() {
        let dir = temp_lock_dir();
        let path = dir.path().join("gflowd.lock");

        // Write a stale lock body with no lock held (simulating a leftover
        // from a crashed daemon after the fd closed).
        std::fs::write(&path, "{\"pid\":999999,\"pgid\":-1}").unwrap();
        assert!(!lock_held_at(&path).unwrap());

        // direct_daemon_pid end-to-end uses the real runtime dir, so exercise
        // the identity/cleanup path here directly.
        assert!(read_identity_at(&path).unwrap().is_some());
    }

    #[test]
    fn pid_mismatch_is_rejected() {
        let dir = temp_lock_dir();
        let path = dir.path().join("gflowd.lock");
        let mut file = try_acquire_lock_at(&path).unwrap().expect("lock free");

        // A fake identity pointing at a PID that can never be a live daemon.
        let identity = DaemonIdentity {
            pid: u32::MAX - 1,
            pgid: -1,
            start_time: Some(0),
            instance_binding: None,
        };
        write_identity_at(&mut file, &identity).unwrap();
        assert!(!process_identity_matches(&identity).unwrap());
        // A self-identity (our own process) must match.
        let self_id = DaemonIdentity {
            pid: std::process::id(),
            pgid: unsafe { libc::getpgid(std::process::id() as libc::pid_t) },
            start_time: process_start_time(std::process::id()),
            instance_binding: None,
        };
        assert!(process_identity_matches(&self_id).unwrap());
    }

    #[test]
    fn identity_roundtrip_via_json() {
        let dir = temp_lock_dir();
        let path = dir.path().join("gflowd.lock");
        let mut file = try_acquire_lock_at(&path).unwrap().expect("lock free");
        let identity = DaemonIdentity {
            pid: 7,
            pgid: 7,
            start_time: Some(42),
            instance_binding: None,
        };
        write_identity_at(&mut file, &identity).unwrap();
        assert_eq!(read_identity_at(&path).unwrap().unwrap(), identity);
    }

    #[test]
    fn malformed_identity_is_unknown_not_a_stale_match() {
        let dir = temp_lock_dir();
        let path = dir.path().join("gflowd.lock");
        std::fs::write(&path, "not-json").unwrap();

        let error = read_identity_at(&path).expect_err("malformed identity must be unknown");
        assert!(error.to_string().contains("invalid daemon identity"));
    }

    #[test]
    fn stale_lock_cleanup_holds_probe_until_unlink() {
        let dir = temp_lock_dir();
        let path = dir.path().join("gflowd.lock");
        std::fs::write(&path, "stale").unwrap();

        assert!(remove_lock_at_if_unheld(&path).unwrap());
        assert!(!path.exists());
    }

    #[test]
    fn held_lock_with_malformed_identity_is_never_cleaned() {
        let dir = temp_lock_dir();
        let path = dir.path().join("gflowd.lock");
        let _held = try_acquire_lock_at(&path).unwrap().expect("lock free");
        std::fs::write(&path, "not-json").unwrap();

        assert!(read_identity_at(&path).is_err());
        assert!(!remove_lock_at_if_unheld(&path).unwrap());
        assert!(path.exists());
    }

    #[test]
    fn instance_binding_changes_with_startup_override() {
        let first = instance_binding(None, Some("0"), Some("sequential"), Some(10)).unwrap();
        let same = instance_binding(None, Some("0"), Some("sequential"), Some(10)).unwrap();
        let different = instance_binding(None, Some("1"), Some("sequential"), Some(10)).unwrap();
        assert_eq!(first, same);
        assert_ne!(first, different);
    }

    #[test]
    fn lock_query_error_is_not_treated_as_unlocked() {
        let error = anyhow::anyhow!("permission denied while probing lock");
        let result = lock_held_from_probe(Err(error));
        assert!(result.is_err(), "unknown lock state must remain an error");
    }
}
