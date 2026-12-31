#!/usr/bin/env python3
"""Count a run's water from its scene and frames, without the solver's own sums.

In: rain held constant between knots over the whole grid, plus each inflow
integrated by trapezoids, the last value held. Stored at the end: at least the
lower edge of each cell's depth class (0, 0.1, 0.5, 1.5 m). The top class has
no upper edge and the frames carry no boundary flux, so this cannot close the
balance.

Usage: water_count.py SCENE.json FRAMES.raw [FACTOR]
"""
import json
import math
import sys
from collections import Counter


def total(knots, end, value, trapezoid, scene="scene"):
    """Integral over [0, end] of a series that holds its first and last values."""
    for k in knots:
        v = k[value]
        if not (isinstance(v, (int, float)) and 0 <= v < math.inf):
            sys.exit(f"{scene}: {value} at hour {k['t_s'] / 3600:g} is {v!r}: not an amount of water")
    times = [k["t_s"] for k in knots]
    rates = [k[value] for k in knots]
    if times[0] > 0:
        times, rates = [0, *times], [rates[0] if trapezoid else 0, *rates]
    sum_ = 0.0
    for i, (start, rate) in enumerate(zip(times, rates)):
        stop = times[i + 1] if i + 1 < len(times) else end
        if start >= end:
            break
        upto = min(stop, end)
        after = rate
        if trapezoid and i + 1 < len(times):
            after = rate + (rates[i + 1] - rate) * (upto - start) / (stop - start)
        sum_ += (rate + after) / 2 * (upto - start)
    return sum_


def main():
    scene = json.load(open(sys.argv[1]))
    factor = float(sys.argv[3]) if len(sys.argv) > 3 else 1.0
    if not 0 <= factor < float("inf"):
        sys.exit(f"factor {factor} is not a number of zero or more")
    grid, end = scene["grid"], scene["duration_s"]
    cells, area = grid["nx"] * grid["ny"], grid["cell_m"] ** 2
    rain = total(scene["rain"], end, "mm_h", False, sys.argv[1]) / 3_600_000 * cells * area * factor
    inflow = sum(total(s["series"], end, "m3_s", True, sys.argv[1]) for s in scene["inflows"]) * factor

    data = open(sys.argv[2], "rb").read()
    if len(data) % cells:
        sys.exit("the file does not hold whole frames")
    frames = len(data) // cells
    last = Counter(data[-cells:])
    if set(last) - {0, 1, 2, 3}:
        sys.exit("unknown depth class")
    lower = area * sum(n * (0.0, 0.1, 0.5, 1.5)[c] for c, n in last.items())

    print(f"hours {end / 3600:g}, frames {frames}, factor {factor:g}")
    print(f"rain_m3 {rain:.0f}")
    print(f"inflow_m3 {inflow:.0f}")
    print(f"in_m3 {rain + inflow:.0f}")
    print("final_cells_by_class " + " ".join(str(last[c]) for c in range(4)))
    print(f"final_stored_at_least_m3 {lower:.0f}")
    print(f"not_accounted_at_most_m3 {rain + inflow - lower:.0f}")
    print("final_stored_at_most_m3 " + ("unbounded" if last[3] else "see class edges"))
    print("outflow_m3 unknown")


if __name__ == "__main__":
    main()
