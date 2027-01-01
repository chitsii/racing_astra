"""Race two copies of ASTRA in a private test room and compare every result."""
import argparse
import math
import os
from pathlib import Path
import re
import secrets
import shutil
import statistics
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
ROLES = ("host", "guest")


def race(runs, scratch, args):
    name = "astra.exe" if os.name == "nt" else "astra"
    source = Path(os.environ.get("ASTRA_EXE", ROOT / "target/release" / name)).resolve()
    exe = scratch / name
    shutil.copy2(source, exe)
    if args.window:
        # Freeze shaders and executable together, even during a new build.
        data = source.parent
        if data.parts[-2:] == ("Contents", "MacOS"):
            data = data.parent / "Resources"
        elif not (data / "assets").is_dir():
            data = ROOT
        for folder in ("assets", "shaders"):
            shutil.copytree(data / folder, scratch / folder)
        (scratch / "shots").mkdir()
    env = dict(os.environ, ASTRA_VALIDATION_ROOM=secrets.token_hex(11))
    clients = []
    try:
        for role in ROLES:
            if args.window:
                cmd = [exe, "verify-window", role, str(args.rounds), args.network]
                gpu = env.get(f"ASTRA_{role.upper()}_GPU")
                if gpu:
                    if gpu not in ("vulkan", "dx12", "metal"):
                        raise ValueError("unsupported GPU backend")
                    cmd.append("--" + gpu)
            else:
                cmd = [exe, "verify-peer", role, str(args.rate), str(args.rounds), args.network]
            user = scratch / "profile" / role
            user.mkdir(parents=True)
            with (runs / (role + ".log")).open("w", encoding="utf-8") as log:
                clients.append(subprocess.Popen(cmd, cwd=ROOT, env=dict(env, LOCALAPPDATA=str(user), HOME=str(user)),
                                                stdout=log, stderr=subprocess.STDOUT))
        codes = [p.wait() for p in clients]
    finally:
        for p in clients:
            if p.poll() is None:
                p.terminate()
                p.wait()
        # Only the captures and logs are useful after the test. The packaged
        # executable and several hundred MB of assets share the temp lifetime.
        if args.window:
            output = runs / "snapshot" / "shots"
            output.mkdir(parents=True, exist_ok=True)
            for image in (scratch / "shots").glob("duel-*.png"):
                image.replace(output / image.name)
    if any(codes):
        raise SystemExit(f"Peer error {codes}, see logs in {runs}")


def report(runs, rounds):
    records = []
    for role in ROLES:
        log = (runs / (role + ".log")).read_text("utf-8", errors="replace")
        rows = [line for line in log.splitlines() if line.startswith("RESULT ")]
        payload = [float(x) for x in re.findall(r"([\d.]+) B/s", log)]
        if len(rows) != rounds or len(payload) != rounds:
            raise SystemExit(f"Incomplete {role} log in {runs}")
        direct = re.findall(r"(?:P2P|direct) (true|false)", log)
        delay = [int(x) for x in re.findall(r"(\d+) ms\s+direct", log)]
        peaks = [int(x) for x in re.findall(r"peak RTT (\d+) ms", log)]
        summary = f"{role} mean game payload {statistics.mean(payload):.1f} B/s"
        if delay:
            summary += f", median sampled RTT {statistics.median(delay):g} ms"
        if peaks:
            summary += f", peak RTT {max(peaks)} ms"
        if direct:
            summary += f", direct {direct.count('true')}/{len(direct)} samples"
        print(summary, flush=True)
        records.append(rows)
    for i, (host, guest) in enumerate(zip(*records), 1):
        if host != guest or not host.startswith(f"RESULT {i}: "):
            raise SystemExit(f"Round {i} mismatch\n{host}\n{guest}")
        print(host)
    print(f"Both processes agree on all {rounds} results")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rate", type=float, nargs="?", default=1)
    parser.add_argument("rounds", type=int, nargs="?", default=2)
    parser.add_argument("network", nargs="?", default="auto", choices=["auto", "lan", "relay"])
    parser.add_argument("window", nargs="?", choices=["window"])
    args = parser.parse_args()
    if not math.isfinite(args.rate) or args.rate <= 0 or args.rounds < 1:
        parser.error("require positive rate and round count")
    if args.window and (args.rate != 1 or args.rounds > 10):
        parser.error("window mode runs in real time for 1 to 10 rounds")
    tag = os.environ.get("ASTRA_TEST_RUN", "")
    if not all(c.isalnum() or c in "-_" for c in tag):
        parser.error("invalid run tag")
    name = args.network + ("-window" if args.window else "") + ("-" + tag if tag else "")
    runs = ROOT / "shots" / name
    runs.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=runs, prefix="session-") as temp:
        race(runs, Path(temp), args)
    report(runs, args.rounds)


if __name__ == "__main__":
    main()
