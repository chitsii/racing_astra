"""Compare digital inputs on all 30 Breakline layouts without opening a window."""
from itertools import product
import json
from statistics import mean, median

from check_play import require, run, TRACKS


def races(flags=""):
    rows = {}
    for line in run("race::breakline::trial::all_lines", "more " + flags):
        if not line.startswith("LINE "):
            continue
        head, values = line.split("[", 1)
        key = tuple(map(int, head.split()[1:]))
        row = json.loads("[" + values)
        require(len(row) == 20 and key not in rows, f"Invalid sample {key}")
        rows[key] = row
    modes = [2] if "duel" in flags else range(3)
    require(set(rows) == set(product(TRACKS, range(2), modes, range(7))), "Missing samples")
    return rows


def solo():
    rows = races()
    wins = []
    for i, name in enumerate(["steer / timed nitro", "air battle", "air battle / lane choices"]):
        subset = [r for (*_, mode, _), r in rows.items() if mode == i]
        won = sum(r[1] == 1 for r in subset)
        wins.append(won)
        print(f"{name:28s} {won:3d}/{len(subset)} wins, {mean(r[0] for r in subset) / 100:.2f} s, "
              f"{mean(r[1] for r in subset):.2f} mean place, "
              f"{mean(r[2] for r in subset):.2f} vaults, {mean(r[3] for r in subset):.2f} refills, "
              f"{mean(r[4] for r in subset):.2f} smashes")
    require(wins[0] < wins[1] < wins[2], "Strategy order inverted")
    require(wins[0] < len(rows) / 12, "Unbraked nitro wins too often")
    gain = [(v[0] - rows[i, rev, 2, phase][0]) / 100
            for (i, rev, mode, phase), v in rows.items() if mode == 1]
    print(f"Lane choices faster on {sum(x > 0 for x in gain)}/{len(gain)} identical grids. "
          f"Mean saving {mean(gain):.2f} s")
    require(mean(gain) > 0 and median(gain) > 0, "Avoiding a barrier should matter")


def duels():
    all_runs = []
    for side, lab in (("left", "duel"), ("right", "duel swap")):
        subset = list(races(lab).values())
        print(f"Driver 1 starting {side} won {sum(r[1] == 1 for r in subset)}/{len(subset)}")
        all_runs.extend(subset)
    n = len(all_runs)
    changes = mean(r[12] for r in all_runs)
    close = sum(abs(r[19]) < 100 for r in all_runs)
    ratio = sum(r[1] == 1 for r in all_runs) / n
    print(f"Paired grids, {n} races. P1 wins {ratio:.1%}, {changes:.2f} lead changes after 3 s, "
          f"{close} within 1 s, {mean(r[18] for r in all_runs):.2f} walls broken")
    require(.4 < ratio < .6 and changes > 1 and close > n / 2, "Check duel balance")


if __name__ == "__main__":
    solo()
    duels()
