"""ACC-E3 synthetic exact products. No GPU access in default CPU mode."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import time

import torch as t


def check(y, ref):
    if y.shape != ref.shape or y.dtype != t.float32 or not t.isfinite(y).all():
        return False, None, None
    delta = (y.double() - ref).abs()
    absolute = delta.max().item()
    relative = (delta / ref).max().item()
    return absolute == relative == 0, absolute, relative


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--gpu-uuid", help="requires prior authorization and GFlow allocation")
    args = parser.parse_args()
    t.set_num_threads(4)
    t.set_float32_matmul_precision("highest")
    t.backends.cuda.matmul.allow_tf32 = False
    n = 2048
    rng = t.Generator().manual_seed(20261216)
    a, b = t.randint(1, 17, (2, n, n), generator=rng).float() / 16
    ref = a.double() @ b.double()
    good = a @ b
    bad = good.clone()
    bad[0, 0] += 1 / 256
    controls = [check(y, ref)[0] for y in
                (good, bad, good[:-1], good * float("nan"), good * float("inf"))]
    if controls != [True, False, False, False, False]:
        raise RuntimeError(controls)
    print(json.dumps(dict(controls=controls, minimum=ref.min().item(),
                          maximum=ref.max().item(), torch=t.__version__)), flush=True)
    if args.gpu_uuid is None:
        return
    if os.environ.get("CUDA_VISIBLE_DEVICES") not in ("2", args.gpu_uuid):
        raise RuntimeError("unexpected GFlow visibility")
    out = Path("results/ACC-E3-R1/A1")
    out.mkdir(parents=True, exist_ok=False)
    if not t.cuda.is_available() or t.cuda.device_count() != 1:
        raise RuntimeError("need exactly one visible CUDA device")
    props = t.cuda.get_device_properties(0)
    if (str(props.uuid).lower().removeprefix("gpu-") != args.gpu_uuid.lower().removeprefix("gpu-")
            or "RTX PRO 6000" not in props.name or t.backends.cuda.matmul.allow_tf32):
        raise RuntimeError("identity or precision mismatch")
    x, w, truth = a.cuda(), b.cuda(), ref.cuda()
    info = dict(experiment="ACC-E3-R1-A1", pid=os.getpid(), ppid=os.getppid(),
                model=props.name, cuda=t.version.cuda, torch=t.__version__,
                available=t.cuda.is_available(), tf32=t.backends.cuda.matmul.allow_tf32,
                device=str(x.device), dtype=str(x.dtype), shape=list(x.shape), controls=controls)
    t.cuda.synchronize()
    info["start_ns"] = time.time_ns()
    print(json.dumps(info), flush=True)
    start = time.monotonic()
    for i in range(65536):
        row, col = i % n, i // n
        y = x.roll(row, 0) @ w.roll(col, 1)
        valid, absolute, relative = check(y, truth.roll((row, col), (0, 1)))
        if y.device != x.device or not valid:
            raise RuntimeError((i, absolute, relative))
        if time.monotonic() - start >= 60:
            break
    t.cuda.synchronize()
    info.update(end_ns=time.time_ns(), count=i + 1, row=row, col=col,
                max_absolute=absolute, max_relative=relative)
    if i + 1 < 256:
        raise RuntimeError("insufficient verified products")
    raw = y.cpu().numpy().tobytes()
    (out / "last.f32").write_bytes(raw)
    info["last_sha256"] = hashlib.sha256(raw).hexdigest()
    data = json.dumps(info, sort_keys=True, allow_nan=False).encode()
    (out / "result.json").write_bytes(data)
    print(json.dumps(dict(info, sha256=hashlib.sha256(data).hexdigest())))


if __name__ == "__main__":
    main()
