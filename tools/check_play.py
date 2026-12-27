"""Run the five-button handling and race-balance checks. No window or network."""
import json
import os
import subprocess
import sys
from itertools import product
from pathlib import Path
from statistics import mean

ROOT = Path(__file__).resolve().parents[1]
TRACKS = range(15)


def require(ok, reason):
    if not ok:
        raise SystemExit(f"FAILED: {reason}")


def run(test, lab="", ignored=True):
    cmd = ["cargo", "test", "--locked", "--release", test, "--", "--exact", "--nocapture"]
    if ignored:
        cmd.append("--ignored")
    print(f"Running {test} {lab}", flush=True)
    result = subprocess.run(
        cmd, cwd=ROOT, env={**os.environ, "ASTRA_LAB": lab},
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, encoding="utf-8", errors="replace",
    )
    if result.returncode or "test result: ok. 1 passed;" not in result.stdout:
        print(result.stdout, file=sys.stderr)
        raise SystemExit(f"Test failed or not found: {test}")
    return result.stdout.splitlines()


def grid(test, lab, prefix, *axes):
    """Check that all track/direction/strategy/input-phase tuples are present exactly once."""
    rows = {}
    for line in run("car::action::keys::" + test, lab):
        if not line.startswith(prefix + " "):
            continue
        ids, data = line.split("[", 1)
        key = tuple(map(int, ids.split()[1:]))
        require(key not in rows, f"{prefix} duplicate {key}")
        rows[key] = json.loads("[" + data)
    require(set(rows) == set(product(*axes)), f"{prefix} incomplete results")
    return rows


def solo():
    cruise = {}
    for line in run("race::traffic::unattended"):
        if line.startswith("CRUISE "):
            _, track, level, boost, rank, *_ = line.split()
            if level == "1":
                cruise[int(track), boost] = int(rank)
    require(set(cruise) == set(product(TRACKS, ("false", "true"))), "missing unattended races")
    print(f"No steering: {list(cruise.values()).count(1)}/{len(cruise)} wins")
    require(min(cruise.values()) > 1, "unattended driver won a race")

    rows = grid("keys_only", "1 rotate", "KEYS", TRACKS, range(7), range(7))
    strategies = [
        "steer on throttle", "brake, pads and nitro", "also attack", "also counter",
        "also anticipate turns and drift", "repeat nitro", "repeat nitro and jump",
    ]
    wins = []
    for mode, name in enumerate(strategies):
        places = [int(data[1]) for (_, m, _), data in rows.items() if m == mode]
        wins.append(places.count(1))
        print(f"{name:32} {wins[-1]:3}/{len(places)} wins   mean rank {mean(places):.2f}")
    require(wins[1] > max(wins[0], wins[5], wins[6]), "repeating inputs beats braking")
    require(wins[3] > wins[2], "countering has lost its advantage")
    require(wins[4] > wins[3] and wins[4] > len(rows) / 14, "advanced play needs a reward")


def duels():
    rows = grid("duel_profiles", "deep", "DUEL", TRACKS, range(2), range(8), range(6))
    # Profile 1 uses two independently timed advanced drivers on matching cars.
    equal = [d for (_, _, mode, _), d in rows.items() if mode == 1]
    victims = [d for d in equal if d[9] != -1]
    require(victims, "no attacks landed")
    win = mean(d[0] == 0 for d in equal)
    changes = mean(d[4] for d in equal)
    recovered = mean(d[10] for d in victims)
    late = mean(d[13] for d in equal)
    print(f"{len(rows)} duels. Matched drivers in {len(equal)} of them:")
    print(f"P1 wins {win:.1%}, lead changes {changes:.2f}, "
          f"late gap under 20 m {late:.1%}, first victim later ahead {recovered:.1%}")
    require(0.35 < win < 0.65, "large starting-side bias")
    require(changes > 1 and recovered > 0.5 and late > 0.5, "races no longer competitive")


def challenges():
    # The Rust side asserts that all medals are attainable with digital input alone.
    missions = run("challenge::tests::challenge_routes", ignored=False)
    ids = {int(s.split()[1]) for s in missions if s.startswith("MISSION ")}
    require(ids == set(range(75)), "missing missions")
    results = {}
    for line in run("car::action::keys::practice_laps"):
        if not line.startswith("KEYLAP "):
            continue
        _, track, reverse, wet, goal, data = line.split(maxsplit=5)
        grades, end = json.JSONDecoder().raw_decode(data)
        times = json.loads(data[end:])
        key = (int(track), int(reverse), int(wet))
        require(key not in results and len(grades) == len(times) == 8, f"bad lap data {key}")
        require(float(goal) > 0 and max(grades[4:]) == 4, f"no platinum lap {key}")
        results[key] = sum(t > 0 for t in times[4:])
    require(set(results) == set(product(TRACKS, range(2), (0, 3, 2))), "incomplete lap coverage")
    print(f"Gold in {len(ids)} challenges, platinum in {len(results)} time-trial configurations, "
          f"clean advanced laps {sum(results.values())}/{4 * len(results)}")


if __name__ == "__main__":
    solo()
    duels()
    challenges()
    print("PASSED. These are deterministic game probes, not human playtest results.")
