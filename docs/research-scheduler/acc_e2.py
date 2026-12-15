"""Bounded synthetic GEMM acceptance. Default mode is CPU preflight."""
import hashlib
import json
import os
from pathlib import Path
import sys
import time

import torch as t

t.set_num_threads(4)
t.set_float32_matmul_precision("highest")
t.backends.cuda.matmul.allow_tf32 = False
n = 1024
rng = t.Generator().manual_seed(20261215)
a, b = t.randint(1, 17, (2, n, n), generator=rng).float() / 16
ref = a.double() @ b.double()


def check(y, target):
    if y.shape != target.shape or y.dtype != t.float32 or not t.isfinite(y).all():
        return False, None, None
    delta = (y.double() - target).abs()
    absolute = delta.max().item()
    relative = (delta / target).max().item()
    return absolute == relative == 0, absolute, relative


def main():
    assert not t.backends.cuda.matmul.allow_tf32
    good = a @ b
    bad = good.clone()
    bad[0, 0] += 1 / 256
    controls = [check(good, ref)[0], check(bad, ref)[0],
                check(good[:-1], ref)[0], check(good * float("nan"), ref)[0],
                check(good * float("inf"), ref)[0]]
    if controls != [True, False, False, False, False]:
        raise RuntimeError(controls)
    print(json.dumps(dict(controls=controls, minimum=ref.min().item(),
                          maximum=ref.max().item())), flush=True)
    if sys.argv[1:] != ["--gpu"]:
        return
    out = Path("results/ACC-E2-R1/A1")
    out.mkdir(parents=True, exist_ok=False)
    assert t.cuda.is_available() and t.cuda.device_count() == 1
    name = t.cuda.get_device_name(0)
    assert "RTX 3060" in name
    x, w = a.cuda(), b.cuda()
    expected = ref.cuda()
    records = []
    t.cuda.synchronize()
    start = time.time_ns()
    for shift in range(256):
        y = x.roll(shift, 0) @ w
        assert y.device == x.device and y.is_cuda
        records.append(check(y, expected.roll(shift, 0)))
    t.cuda.synchronize()
    end = time.time_ns()
    raw = y.cpu().numpy().tobytes()
    (out / "last.f32").write_bytes(raw)
    result = dict(experiment="ACC-E2-R1-A1", pid=os.getpid(), ppid=os.getppid(),
                  started_ns=start, ended_ns=end, device=str(y.device), model=name,
                  available=t.cuda.is_available(), torch=t.__version__, cuda=t.version.cuda,
                  tf32=t.backends.cuda.matmul.allow_tf32, dtype=str(y.dtype),
                  shape=list(y.shape), checks=records, passed=all(r[0] for r in records),
                  last_sha256=hashlib.sha256(raw).hexdigest())
    data = json.dumps(result, allow_nan=False).encode()
    (out / "result.json").write_bytes(data)
    del result["checks"]
    print(json.dumps(dict(result, count=len(records), sha256=hashlib.sha256(data).hexdigest())))
    if not result["passed"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
