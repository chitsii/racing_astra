"""Render the shipped archive with both Windows backends. No interactive windows."""
import os
from pathlib import Path
import subprocess
import tempfile
from zipfile import ZipFile

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SHOTS = ROOT / "shots"
ARCHIVE = Path(os.environ.get("ASTRA_ARCHIVE", ROOT / "dist" / "ASTRA-Windows-x64.zip"))

SCENES = {
    f"body{i}_{paint}": f"screen=home,ui=0,car={i},paint={paint}"
    for i in range(6)
    for paint in (0, 1)
}
SCENES.update({
    f"seat{i}": f"screen=run,time=7.8,track=0,view=2,car={i},weather={2 if i % 2 else 0}"
    for i in range(6)
})
SCENES.update({
    "race": "screen=run,time=6.5,track=0",
    "hood": "screen=run,time=5,track=6,car=1,view=3",
    "mirror": "screen=run,time=12,track=14,view=2,car=2",
    "grid": "screen=run,time=6,track=14,view=0,car=2",
    "attack": "screen=review,track=0,time=0.98",
    "lesson": "screen=school,sel=0",
    "overhead": "screen=retry,track=0,time=1.328,defend=166",
    # The raised camera crosses a lamp 282 input frames into this exercise.
    "lamp": "screen=retry,track=0,time=2.3501,defend=166",
    "tunnel": "screen=run,track=1,weather=2,s=2790,lane=-4,v=66,fx=stomp,ticks=57",
    "tunnel_back": "screen=run,track=5,rev=1,s=1930,lane=4,v=75,fx=upper,ticks=90,defend=81",
    "banner": "screen=run,track=0,s=-29,lane=0,v=68,fx=stomp,ticks=62",
    "roof": "screen=retry,track=0,time=1.328,defend=166,view=2",
    "retry": "screen=retry,track=0,time=0",
    "counter": "screen=retry,track=0,time=3.6,defend=166",
    "recovery": "screen=retry,track=0,time=3.6,defend=900",
    "gravity": "screen=retry,track=14,time=1.34,view=2,defend=63",
    "breakline_home": "screen=home,rule=4",
    "breakline_room": "screen=event,mode=duel,sel=6,rule=4",
    "lesson_dodge": "screen=school,sel=4",
    "lesson_gate": "screen=school,sel=5",
    "dodge_lane": "screen=run,time=4,v=62,s=64,lane=0,fx=guard,ticks=115",
    "dodge_brake": "screen=run,time=4,v=62,s=64,lane=0,fx=brake,ticks=115",
})
SCENES.update({
    "wall_" + name: "screen=run,mode=duel,rule=4,time=4,hold=0,v=76," + flags
    for name, flags in {
        "trigger": "fx=switch,s=277,lane=-2.8,ticks=0",
        "left": "fx=line,s=27,lane=0,turn=-1,ticks=0",
        "right": "fx=line,s=27,lane=0,turn=1,ticks=0",
        "reverse": "fx=line,rev=1,s=35,lane=2.8,ticks=0,weather=2,track=8,view=2",
        "vault": "fx=vault,s=50,lane=2.8,defend=0,ticks=57",
        "crash": "fx=line,s=20,lane=2.8,ticks=43",
        "charge": "fx=line,s=43,lane=2.8,turn=-1,ticks=75",
    }.items()
})


SCENES.update({
    f"tail{i}_{q}": f"screen=school,sel=0,rival={i},reserve={q}"
    for i in range(6)
    for q in (14, 15, 30)
})


def frame(folder, backend, key):
    path = folder / f"{backend}_{key}.png"
    with Image.open(path) as image:
        assert image.size == (1280, 720), path
        return np.asarray(image.convert("RGB"), dtype=np.int16)


def check_fuel(output, backend, i):
    # The rehearsal begins with the rival nine metres ahead. Within this
    # bumper crop a single amber light becomes two separate blue lights.
    def tail(q):
        return frame(output, backend, f"tail{i}_{q}")[325:355, 610:670]
    dark, one, two = (tail(q) for q in (14, 15, 30))
    amber = (one[:, :, 0] - dark[:, :, 0] > 70) & (one[:, :, 0] > one[:, :, 2] + 50)
    cyan = (two[:, :, 2] - dark[:, :, 2] > 70) & (two[:, :, 2] > two[:, :, 0] + 50)
    counts = [int(amber[:, 21:39].sum()), int(cyan[:, :27].sum()),
              int(cyan[:, 33:].sum()), int(cyan[:, 28:32].sum())]
    print(backend, "fuel", i, "amber / cyan L / cyan R / gap", counts, flush=True)
    assert min(counts[:3]) > 30 and counts[3] < 8, (i, counts)


def check_lanes(output, backend):
    # Both poses and lighting are identical. Moving the wall must exchange
    # orange and blue across the driving surface, even if both GPUs agree.
    def colors(name):
        pixels = frame(output, backend, "wall_" + name)[330:660, 100:1180]
        return pixels[:, :, 0] - pixels[:, :, 2]
    swap = colors("left") - colors("right")
    left = int((swap[:, :480] > 70).sum())
    right = int((swap[:, 600:] < -70).sum())
    print(backend, "opposite lanes", left, right, "pixels changed", flush=True)
    assert min(left, right) > 16000, (backend, left, right)


def check(root):
    output = root / "shots"
    for backend in ("vulkan", "dx12"):
        requests = [f"{backend}_{k}:{params},ss=1,size=1280x720" for k, params in SCENES.items()]
        p = subprocess.run([root / "ASTRA.exe", "show", "--" + backend, *requests],
                           cwd=SHOTS, env=dict(os.environ, LOCALAPPDATA=str(root / "local")),
                           timeout=360, capture_output=True)
        log = (p.stdout + p.stderr).decode("utf-8", errors="replace")
        (SHOTS / f"render-{backend}.log").write_text(log, encoding="utf-8")
        p.check_returncode()
        adapter = log.splitlines()[0].strip().lower()
        assert adapter.endswith(" " + backend), (backend, adapter)
        print(adapter, flush=True)
        # Changing only the paint must affect a visible area of the actual car.
        # This detects a missing instance even if both APIs have the same bug.
        for i in range(6):
            a, b = (frame(output, backend, f"body{i}_{p}") for p in (0, 1))
            changed = (np.abs(a - b).max(axis=2) > 30).mean()
            print(backend, "car", i, f"paint coverage {changed:.2%}", flush=True)
            assert changed > 0.013, (backend, i, changed)
            check_fuel(output, backend, i)

        check_lanes(output, backend)

        # A nearby lamp previously covered the whole view for a single frame.
        # The actual paint on the orange car has to survive the depth pass.
        car = frame(output, backend, "lamp")[200:605, 300:980]
        visible_car = ((car[:, :, 0] - car[:, :, 1] > 32) & (car[:, :, 0] > 90)).sum()
        print(backend, "lamp crossing", visible_car, "paint pixels", flush=True)
        assert visible_car > 950, (backend, visible_car)

    # Allow small differences in rasterization, sky sampling and post processing.
    for key in SCENES:
        delta = np.abs(frame(output, "dx12", key) - frame(output, "vulkan", key))
        mean = float(delta.mean())
        visible = (delta.mean(axis=2) > 22).mean()
        print(key, f"mean {mean:.3f} significant {visible:.3%}", flush=True)
        assert mean < 2 and visible < 0.02, (key, mean, visible)
    print(f"PASSED {len(SCENES)} scenes across Vulkan and DX12")


if __name__ == "__main__":
    SHOTS.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=SHOTS, prefix="映像 テスト ") as temp:
        with ZipFile(ARCHIVE) as archive:
            archive.extractall(temp)
        check(Path(temp) / "ASTRA")
