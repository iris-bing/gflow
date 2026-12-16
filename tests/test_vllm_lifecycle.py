"""CPU-only subprocess fixtures. No vLLM, model, device or daemon required."""
import hashlib
import multiprocessing as mp
import os
from pathlib import Path
from types import SimpleNamespace
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))


def worker(stop, ready, exit_code, flag=None):
    if flag is not None:
        flag.touch()
    ready.set()
    stop.wait(6)
    if flag is not None:
        flag.unlink()
    raise SystemExit(exit_code)


class SyncMPClient:
    def __init__(self, proc, stop):
        self.resources = SimpleNamespace(engine_manager=SimpleNamespace(processes=[proc]))
        self.stop = stop
        self.calls = []

    def shutdown(self, timeout):
        self.calls.append(timeout)
        self.stop.set()
        self.resources.engine_manager.processes[0].join(timeout)


def engine_main(ready, stop, connection, explicit, flag):
    child = mp.Process(target=worker, args=(stop, ready, 0, flag))
    child.start()
    core = SyncMPClient(child, stop)
    llm = SimpleNamespace(llm_engine=SimpleNamespace(engine_core=core))

    def write_result():
        result = flag.with_name("output")
        with result.open("xb") as stream:
            stream.write(b"result")
            stream.flush()
            os.fsync(stream.fileno())
        connection.send(hashlib.sha256(result.read_bytes()).hexdigest())

    if explicit:
        from vllm_lifecycle import managed_vllm
        with patch("vllm_lifecycle.version", return_value="0.28.0"):
            with managed_vllm(lambda: llm, timeout=2):
                write_result()
    else:
        write_result()
        # Model a parent exiting without waiting for a live worker.
        os._exit(0)


@unittest.skipUnless(sys.platform == "linux", "Linux process identities")
class Lifecycle(unittest.TestCase):
    def test_parent_exit_and_last_write_do_not_prove_worker_exit(self):
        # A private file lets the grandchild acknowledge exit after reparenting.
        for explicit in [False, True]:
            with self.subTest(explicit=explicit), tempfile.TemporaryDirectory() as tmp:
                flag = Path(tmp) / "live"
                ready, stop = mp.Event(), mp.Event()
                receive, send = mp.Pipe(duplex=False)
                engine = mp.Process(target=engine_main, args=(ready, stop, send, explicit, flag))
                engine.start()
                try:
                    self.assertTrue(ready.wait(4))
                    self.assertTrue(receive.poll(4))
                    self.assertEqual(receive.recv(), hashlib.sha256(b"result").hexdigest())
                    engine.join(4)
                    self.assertEqual(engine.exitcode, 0)
                    self.assertEqual(flag.exists(), not explicit)
                    self.assertEqual((Path(tmp) / "output").read_bytes(), b"result")
                finally:
                    stop.set()
                    engine.join(3)
                    for _ in range(200):
                        if not flag.exists():
                            break
                        time.sleep(.01)
                    self.assertFalse(flag.exists())
                    receive.close()
                    send.close()


@unittest.skipUnless(sys.platform == "linux", "Linux process identities")
class Adapter(unittest.TestCase):
    def start_engine(self, code=0):
        self.stop = mp.Event()
        self.ready = mp.Event()
        self.proc = mp.Process(target=worker, args=(self.stop, self.ready, code))
        self.proc.start()
        self.addCleanup(self.proc.join, 3)
        self.addCleanup(self.stop.set)
        self.assertTrue(self.ready.wait(3))
        self.core = SyncMPClient(self.proc, self.stop)
        self.llm = SimpleNamespace(llm_engine=SimpleNamespace(engine_core=self.core))

    def managed(self):
        from vllm_lifecycle import managed_vllm
        return managed_vllm(lambda: self.llm, timeout=1)

    def test_application_failure_wins_over_shutdown_error(self):
        self.start_engine()
        with patch("vllm_lifecycle.version", return_value="0.28.0"), \
             patch.object(self.core, "shutdown", side_effect=TimeoutError) as shutdown:
            with self.assertLogs("vllm_lifecycle", level="ERROR"), self.assertRaises(SystemExit) as caught:
                with self.managed():
                    raise SystemExit(37)
            self.assertEqual(caught.exception.code, 37)
            shutdown.assert_called_once_with(timeout=1)

    def test_replaced_worker_is_never_closed(self):
        self.start_engine()
        with patch("vllm_lifecycle.version", return_value="0.28.0"):
            with self.assertRaises(ChildProcessError):
                with self.managed():
                    self.core.resources.engine_manager.processes.clear()
            self.assertEqual(self.core.calls, [])

    def test_shutdown_return_with_live_worker_is_not_success(self):
        self.start_engine()
        with patch("vllm_lifecycle.version", return_value="0.28.0"), \
             patch.object(self.core, "shutdown", return_value=None):
            with self.assertRaises(TimeoutError):
                with self.managed():
                    pass

    def test_keyboard_interrupt_closes_worker_once(self):
        self.start_engine()
        with patch("vllm_lifecycle.version", return_value="0.28.0"):
            with self.assertRaises(KeyboardInterrupt):
                with self.managed():
                    raise KeyboardInterrupt
        self.assertEqual(self.core.calls, [1])
        self.assertEqual(self.proc.exitcode, 0)

    def test_nonzero_engine_exit_fails_the_job(self):
        self.start_engine(9)
        with patch("vllm_lifecycle.version", return_value="0.28.0"):
            with self.assertRaisesRegex(ChildProcessError, "status 9"):
                with self.managed():
                    pass

    def test_invalid_deadlines_prevent_engine_creation(self):
        from vllm_lifecycle import managed_vllm
        for timeout in (0, -1, float("nan"), float("inf"), True):
            with self.subTest(timeout=timeout), self.assertRaises(ValueError):
                with managed_vllm(lambda: self.fail("factory called"), timeout=timeout):
                    pass

    def test_unsupported_version_never_creates_engine(self):
        from vllm_lifecycle import managed_vllm
        with patch("vllm_lifecycle.version", return_value="unknown"):
            with self.assertRaises(RuntimeError):
                with managed_vllm(lambda: self.fail("factory called"), timeout=1):
                    pass


if __name__ == "__main__":
    unittest.main()
