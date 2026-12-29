#!/usr/bin/env python3
"""Compare the computed lines of data/towns/maps with BCN's river network.

The rule is in CHANNEL_CHECK.md. Needs `scripts/fetch.py hydro`; writes
data/towns/channel-check.csv (Atacama) and <region>-channel-check.csv. Standard library and the GDAL command line tools.
"""
import array
import csv
import json
import math
import os
import subprocess
import zipfile
from pathlib import Path

from prepare import TOWNS_GRIDS, towns_work

CELL = 90
ROOT = Path(__file__).resolve().parent.parent
DATA = Path(os.environ.get("CAUCE_DATA", ROOT / "raw-data"))
TOWNS = ROOT / "data" / "towns"
AREA_M, TOLERANCES_M, SMALLEST = 500, (200, 100, 400), 3
NOTE = ("Acuerdo entre dos mapas, no comprobado en terreno ni nivel de peligro / Agreement "
        "between two maps, not checked on the ground, not a hazard level. Official layer: "
        "Biblioteca del Congreso Nacional de Chile. Census INE (CC BY-SA 4.0); see CHANNEL_CHECK.md")


def official(region):
    """The official lines burnt on the grid of the maps, 1 byte per cell."""
    work = DATA / "work" / "hydro"
    west, south, east, north, _ = TOWNS_GRIDS[region]
    raster = work / f"bcn-{region}.bin"
    utm = work / "bcn.gpkg"
    if not utm.exists():
        with zipfile.ZipFile(DATA / "hydro" / "bcn" / "Red_Hidrografica.zip") as z:
            z.extractall(work)
        subprocess.run(["ogr2ogr", "-f", "GPKG", "-t_srs", "EPSG:32719", "-nln", "lines",
                        "-nlt", "PROMOTE_TO_MULTI",
                        str(utm), str(work / "Red_Hidrografica.shp")], check=True)
    if not raster.exists():
        subprocess.run(["gdal_rasterize", "-q", "-at", "-burn", "1", "-ot", "Byte", "-of", "ENVI",
                        "-te", *map(str, (west, south, east, north)), "-tr", str(CELL), str(CELL),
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


def places(region):
    with open(TOWNS / f"{region}-places.csv", newline="", encoding="utf-8") as f:
        rows = sorted(csv.DictReader(f), key=lambda r: (-int(r["people"]), r["place"]))
    maps = {}
    folder = "maps" if region == "atacama" else f"maps-{region}"
    for meta in (TOWNS / folder).glob("*/meta.json"):
        m = json.loads(meta.read_text(encoding="utf-8"))
        maps[m["comuna"], m["locality"], m["place"]] = (meta.parent, m)
    return [(r, *maps[r["comuna"], r["locality"], r["place"]]) for r in rows[:10]]


def main():
    for region in TOWNS_GRIDS:
        check(region)


def check(region):
    raster = official(region)
    west, _, east, north, _ = TOWNS_GRIDS[region]
    width = (east - west) // CELL
    km2 = array.array("f")
    km2.frombytes((towns_work(region) / "km2.bin").read_bytes())
    out, lost = [], []
    for row, folder, meta in places(region):
        nx, ny = meta["nx"], meta["ny"]
        i0 = (meta["west_m"] - west) // CELL
        j0 = (north - meta["north_m"]) // CELL

        def cells(bytes_, at=lambda x, y: y * nx + x):
            return {(x, y) for y in range(ny) for x in range(nx) if bytes_[at(x, y)]}

        computed = cells((folder / "lines.u8").read_bytes())
        mapped = cells(raster, lambda x, y: (j0 + y) * width + i0 + x)
        blocks = cells((folder / "blocks.u8").read_bytes())
        # The official lines of the whole map, for whoever draws it.
        (folder / "official.u8").write_bytes(
            bytes((x, y) in mapped for y in range(ny) for x in range(nx)))
        area = grow(blocks, AREA_M)
        # Each official channel the computation does not show, and what the terrain
        # gives it: the largest catchment within 200 m of it, and how far our line is.
        shown = grow(computed, TOLERANCES_M[0])
        for group in channels(mapped & area):
            if mostly_near(group, shown):
                continue
            largest = max(km2[(j0 + y + j) * width + i0 + x + i]
                          for x, y in group for i, j in offsets(TOLERANCES_M[0]))
            away = sorted(min((math.hypot(a - x, b - y) for x, y in computed), default=math.inf)
                          for a, b in group)[len(group) // 2] * CELL
            lost.append({
                "comuna": row["comuna"], "place": row["place"], "cells": len(group),
                "largest_catchment_km2": f"{largest:.1f}",
                "median_distance_to_computed_m": "" if math.isinf(away) else round(away),
                "read_this": NOTE,
            })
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
    name = "channel-check.csv" if region == "atacama" else f"{region}-channel-check.csv"
    with open(TOWNS / name, "w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=list(out[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(out)
    prefix = "" if region == "atacama" else f"{region}-"
    with open(TOWNS / f"{prefix}channel-missing.csv", "w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=["comuna", "place", "cells", "largest_catchment_km2",
                                               "median_distance_to_computed_m", "read_this"],
                                lineterminator="\n")
        writer.writeheader()
        writer.writerows(sorted(lost, key=lambda r: (r["comuna"], r["place"], -r["cells"])))
    small = sum(float(r["largest_catchment_km2"]) < 10 for r in lost)
    print(region, "missing:", len(lost), "of them under 10 km2:", small)
    for tolerance in TOLERANCES_M:
        rows = [r for r in out if r["tolerance_m"] == tolerance]
        total = {k: sum(r[k] for r in rows) for k in
                 ("computed_match", "computed_extra", "official_covered", "official_missing")}
        print(region, tolerance, "m:", total)
    for r in (r for r in out if r["tolerance_m"] == 200):
        print(*r.values())


if __name__ == "__main__":
    main()
