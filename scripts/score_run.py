#!/usr/bin/env python3
"""Score a finished run by the rule of SCORING.md, after checking that it may be.

The run must be complete, made by ENGINE 3 or later from the inputs of the scene
it is scored against, and its water must close:
what the scene puts in, counted here, against the final depths summed here plus
what the solver says left the grid or soaked in.

Usage: score_run.py EVENT_DIR FRAMES.raw [FACTOR]
"""
import array
import csv
import json
import subprocess
import sys
from pathlib import Path

from water_count import total

FRAMES, CLOSES_WITHIN = 145, 1e-4


def main():
    event, frames = Path(sys.argv[1]), Path(sys.argv[2])
    factor = float(sys.argv[3]) if len(sys.argv) > 3 else 1.0
    scene = json.loads((event / "scene.json").read_text())
    grid, end = scene["grid"], scene["duration_s"]
    cells, area = grid["nx"] * grid["ny"], grid["cell_m"] ** 2
    repo = Path(__file__).resolve().parent.parent
    # The first of the two hashes is the physical inputs of the scene.
    now = subprocess.run(["node", "web/scripts/inputs.ts", event.resolve().name],
                         cwd=repo, check=True, capture_output=True, text=True).stdout.split()[0]
    then = Path(f"{frames}.sha256").read_text().split()[0]
    if now != then:
        sys.exit("the frames were computed from other inputs than this scene")
    made = json.loads(Path(f"{frames}.engine").read_text())
    if made["engine"] < 3 or made["factor"] != factor or made["film_m"] is not None:
        sys.exit(f"not a run to score: {made}")
    if frames.stat().st_size != FRAMES * cells or not Path(f"{frames}.depth").exists():
        sys.exit("the run is not complete")
    depth = array.array("d", Path(f"{frames}.depth").read_bytes())
    if sys.byteorder == "big":
        depth.byteswap()
    if len(depth) != cells:
        sys.exit("the final depths do not cover the grid")
    with open(f"{frames}.water.csv") as f:
        last = list(csv.DictReader(f))[-1]
    if float(last["t_s"]) != end:
        sys.exit("the water record stops before the end of the scene")

    rain = total(scene["rain"], end, "mm_h", False) / 3_600_000 * cells * area * factor
    inflow = sum(total(s["series"], end, "m3_s", True) for s in scene["inflows"]) * factor
    stored = sum(depth) * area
    gone = float(last["outflow_m3"]) + float(last["infiltrated_m3"])
    extra = stored + gone - rain - inflow
    print(f"in_m3 {rain + inflow:.0f} stored_m3 {stored:.0f} left_or_soaked_m3 {gone:.0f}")
    print(f"extra_m3 {extra:.0f} ({extra / (rain + inflow):+.2e} of what came in)")
    if abs(extra) > CLOSES_WITHIN * (rain + inflow):
        sys.exit("the water does not close: no score")
    sys.stdout.flush()
    subprocess.run(["cargo", "run", "--release", "-q", "-p", "cauce-scene", "--", "score",
                    str(event.resolve()), str(frames.resolve())],
                   cwd=repo, check=True)


if __name__ == "__main__":
    main()
