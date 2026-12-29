#!/usr/bin/env python3
"""Draw the ten places of Coquimbo and Antofagasta to review one by one on the
page. The seed was committed before the draw was run.

Usage: spot_draw.py  (writes data/checks/spot-places.csv)
"""
import csv
import random
from pathlib import Path

SEED, TAKE = 20261231, 10
ROOT = Path(__file__).resolve().parent.parent


def main():
    places = []
    for region in ("coquimbo", "antofagasta"):
        with open(ROOT / f"data/towns/{region}-places.csv", newline="") as f:
            places += [(region, r["comuna"], r["place"]) for r in csv.DictReader(f)]
    places.sort()
    with open(ROOT / "data/checks/spot-places.csv", "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["region", "comuna", "place"])
        w.writerows(random.Random(SEED).sample(places, TAKE))


if __name__ == "__main__":
    main()
