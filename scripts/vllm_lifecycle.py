"""Experimental Linux adapter for one local vLLM 0.28.0 SyncMPClient.

Use managed_vllm(factory, timeout=...) inside a job with an independent
wall-clock timeout. Only the engine API enforces the supplied timeout.
This module never sends signals or marks a device free.
"""
from contextlib import contextmanager
from importlib.metadata import version
import logging
import math
import os
from pathlib import Path
import time

_LOG = logging.getLogger(__name__)


def _identity(client):
    processes = tuple(client.resources.engine_manager.processes)
    if len(processes) != 1:
        raise ChildProcessError("expected one local vLLM engine")
    proc = processes[0]
    pid = proc.pid
    if not pid or not proc.is_alive():
        raise ChildProcessError("engine not alive")
    stat = Path(f"/proc/{pid}/stat").read_bytes().rsplit(b")", 1)[-1].split()
    if len(stat) < 20 or int(stat[1]) != os.getpid():
        raise ChildProcessError("cannot verify engine parent")
    return proc, pid, int(stat[19])


def _close(client, identity, timeout):
    started = time.monotonic()
    if _identity(client) != identity:
        raise ChildProcessError("engine identity changed")
    proc, pid, _ = identity
    _LOG.info("engine close requested pid=%d monotonic=%f", pid, started)
    client.shutdown(timeout=timeout)
    returned = time.monotonic()
    proc.join(max(0.0, timeout - (returned - started)))
    code = proc.exitcode
    _LOG.info("engine close returned=%f pid=%d exit=%s elapsed=%f",
              returned, pid, code, time.monotonic() - started)
    if code is None:
        raise TimeoutError("engine still active after shutdown")
    if code != 0:
        raise ChildProcessError(f"engine exited with status {code}")
    if returned - started > timeout:
        raise TimeoutError("engine shutdown exceeded its deadline")


@contextmanager
def managed_vllm(factory, *, timeout):
    """Create the engine once and request shutdown on normal or exceptional exit."""
    if isinstance(timeout, bool) or not math.isfinite(timeout) or timeout <= 0:
        raise ValueError("timeout must be finite and positive")
    if version("vllm") != "0.28.0" or not Path("/proc/self/stat").is_file():
        raise RuntimeError("requires vLLM 0.28.0 and Linux procfs")
    llm = factory()
    client = llm.llm_engine.engine_core
    if type(client).__name__ != "SyncMPClient":
        raise TypeError("unsupported vLLM engine client")
    identity = _identity(client)
    primary = None
    try:
        yield llm
    except BaseException as exc:
        primary = exc
        raise
    finally:
        try:
            _close(client, identity, timeout)
        except BaseException:
            if primary is None or (isinstance(primary, SystemExit) and not primary.code):
                raise
            _LOG.exception("secondary shutdown failure, retaining application failure")
