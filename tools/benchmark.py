"""Measure frame time distribution and the corresponding machine load.
Does not enumerate other processes or require admin privileges.
"""
from pathlib import Path
import time, subprocess, sys
import psutil

BASE = Path(__file__).resolve().parent.parent
tag = sys.argv[1] if len(sys.argv) > 1 else "benchmark"
target = BASE / "shots"
target.mkdir(exist_ok=True)
with (target / (tag + ".log")).open("w") as trace, (target / (tag + "-load.csv")).open("w") as samples:
    job = subprocess.Popen([BASE/"target/release/astra.exe", "--bench"], cwd=BASE,
                           stdout=trace, stderr=subprocess.STDOUT)
    game = psutil.Process(job.pid)
    start = time.monotonic()
    print("t,cpu_pct,game_pct,memory_mb", file=samples)
    game.cpu_percent()
    psutil.cpu_percent()
    while job.poll() is None:
        try:
            pct = psutil.cpu_percent(.5)
            print(f"{time.monotonic()-start:.3f},{pct:.1f},{game.cpu_percent()/psutil.cpu_count():.1f},{game.memory_info().rss/2**20:.1f}",file=samples,flush=True)
        except psutil.NoSuchProcess:
            break
    sys.exit(job.wait())
