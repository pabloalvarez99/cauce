#!/usr/bin/env python3
"""Compare the computed lines of data/towns/maps with BCN's river network.

The rule is in CHANNEL_CHECK.md. Needs `scripts/fetch.py hydro`; writes
data/towns/channel-check.csv. Standard library and the GDAL command line tools.
"""
import csv
import json
import math
import os
import subprocess
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = Path(os.environ.get("CAUCE_DATA", ROOT / "raw-data"))
TOWNS = ROOT / "data" / "towns"
# The grid of the town maps (`TOWNS_GRID` of scripts/prepare.py).
WEST, SOUTH, EAST, NORTH, CELL = 249930, 6719940, 600030, 7219980, 90
AREA_M, TOLERANCES_M, SMALLEST = 500, (200, 100, 400), 3
NOTE = ("Acuerdo entre dos mapas, no comprobado en terreno ni nivel de peligro / Agreement "
        "between two maps, not checked on the ground, not a hazard level. Official layer: "
        "Biblioteca del Congreso Nacional de Chile. Census INE (CC BY-SA 4.0); see CHANNEL_CHECK.md")


def official():
    """The official lines burnt on the grid of the maps, 1 byte per cell."""
    work = DATA / "work" / "hydro"
    raster = work / "bcn.bin"
    if not raster.exists():
        with zipfile.ZipFile(DATA / "hydro" / "bcn" / "Red_Hidrografica.zip") as z:
            z.extractall(work)
        utm = work / "bcn.gpkg"
        utm.unlink(missing_ok=True)
        subprocess.run(["ogr2ogr", "-f", "GPKG", "-t_srs", "EPSG:32719", "-nln", "lines",
                        "-nlt", "PROMOTE_TO_MULTI",
                        str(utm), str(work / "Red_Hidrografica.shp")], check=True)
        subprocess.run(["gdal_rasterize", "-q", "-at", "-burn", "1", "-ot", "Byte", "-of", "ENVI",
                        "-te", *map(str, (WEST, SOUTH, EAST, NORTH)), "-tr", str(CELL), str(CELL),
                        str(utm), str(raster)], check=True)
    return raster.read_bytes()


def offsets(radius_m):
    """Cell steps whose centres are within radius_m."""
    n = int(radius_m // CELL)
    return [(i, j) for j in range(-n, n + 1) for i in range(-n, n + 1)
            if math.hypot(i, j) * CELL <= radius_m]


def grow(cells, radius_m):
    steps = offsets(radius_m)
    return {(x + i, y + j) for x, y in cells for i, j in steps}


def channels(cells):
    """Groups of touching cells, at least SMALLEST long."""
    left, found = set(cells), []
    while left:
        group, edge = [], [left.pop()]
        while edge:
            x, y = edge.pop()
            group.append((x, y))
            near = [c for c in ((x + i, y + j) for i in (-1, 0, 1) for j in (-1, 0, 1)) if c in left]
            left.difference_update(near)
            edge += near
        if len(group) >= SMALLEST:
            found.append(group)
    return found


def mostly_near(group, other):
    return 2 * sum(c in other for c in group) >= len(group)


def compare(computed, mapped, area):
    """For each tolerance: computed channels that match and that are extra,
    official channels that are covered and that are missing."""
    ours, theirs = channels(computed & area), channels(mapped & area)
    out = {}
    for tolerance in TOLERANCES_M:
        match = sum(mostly_near(g, grow(mapped, tolerance)) for g in ours)
        covered = sum(mostly_near(g, grow(computed, tolerance)) for g in theirs)
        out[tolerance] = (match, len(ours) - match, covered, len(theirs) - covered)
    return out


def places():
    with open(TOWNS / "atacama-places.csv", newline="", encoding="utf-8") as f:
        rows = sorted(csv.DictReader(f), key=lambda r: (-int(r["people"]), r["place"]))
    maps = {}
    for meta in (TOWNS / "maps").glob("*/meta.json"):
        m = json.loads(meta.read_text(encoding="utf-8"))
        maps[m["comuna"], m["place"]] = (meta.parent, m)
    return [(r, *maps[r["comuna"], r["place"]]) for r in rows[:10]]


def main():
    raster = official()
    width = (EAST - WEST) // CELL
    out = []
    for row, folder, meta in places():
        nx, ny = meta["nx"], meta["ny"]
        i0 = (meta["west_m"] - WEST) // CELL
        j0 = (NORTH - meta["north_m"]) // CELL

        def cells(bytes_, at=lambda x, y: y * nx + x):
            return {(x, y) for y in range(ny) for x in range(nx) if bytes_[at(x, y)]}

        computed = cells((folder / "lines.u8").read_bytes())
        mapped = cells(raster, lambda x, y: (j0 + y) * width + i0 + x)
        blocks = cells((folder / "blocks.u8").read_bytes())
        area = grow(blocks, AREA_M)
        near = grow(blocks, 200)
        for tolerance, (match, extra, covered, missing) in compare(computed, mapped, area).items():
            out.append({
                "comuna": row["comuna"], "place": row["place"], "tolerance_m": tolerance,
                "computed_match": match, "computed_extra": extra,
                "official_covered": covered, "official_missing": missing,
                "computed_line_within_200_m": "yes" if near & computed else "no",
                "official_line_within_200_m": "yes" if near & mapped else "no",
                "read_this": NOTE,
            })
    with open(TOWNS / "channel-check.csv", "w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=list(out[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(out)
    for tolerance in TOLERANCES_M:
        rows = [r for r in out if r["tolerance_m"] == tolerance]
        total = {k: sum(r[k] for r in rows) for k in
                 ("computed_match", "computed_extra", "official_covered", "official_missing")}
        print(tolerance, "m:", total)
    for r in (r for r in out if r["tolerance_m"] == 200):
        print(*r.values())


if __name__ == "__main__":
    main()
