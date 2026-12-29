#!/usr/bin/env python3
"""Compare the computed lines of data/towns/maps with BCN's river network.

The rule is in CHANNEL_CHECK.md. Needs `scripts/fetch.py hydro`. Run it with `--raster` before `cauce-scene towns`,
which measures distances to the official network. Without arguments it writes
data/towns/channel-check.csv (Atacama) and <region>-channel-check.csv for the ten
places of the first rule, <prefix>channel-all.csv for every place, channel-thresholds.csv
and official.u8 in every map folder. Standard library and the GDAL command line tools.
"""
import array
import csv
import json
import math
import os
import subprocess
import sys
import zipfile
from pathlib import Path

from prepare import TOWNS_GRIDS, towns_work

CELL = 90
ROOT = Path(__file__).resolve().parent.parent
DATA = Path(os.environ.get("CAUCE_DATA", ROOT / "raw-data"))
TOWNS = ROOT / "data" / "towns"
AREA_M, TOLERANCES_M, SMALLEST = 500, (200, 100, 400), 3
THRESHOLDS_KM2, DRAWN_KM2 = (10, 1, 0.3), 1
NOTE = ("Acuerdo entre dos mapas, no comprobado en terreno ni nivel de peligro / Agreement "
        "between two maps, not checked on the ground, not a hazard level. Official layer: "
        "Biblioteca del Congreso Nacional de Chile. Census INE (CC BY-SA 4.0); see CHANNEL_CHECK.md")


def official(region):
    """The official lines burnt on the grid of the maps, 1 byte per cell."""
    work = DATA / "work" / "hydro"
    work.mkdir(parents=True, exist_ok=True)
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
    return [(r, *maps[r["comuna"], r["locality"], r["place"]]) for r in rows]


def write(name, rows):
    with open(TOWNS / name, "w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def main():
    if sys.argv[1:] == ["--raster"]:
        for region in TOWNS_GRIDS:
            official(region)
        return
    write("channel-thresholds.csv", [row for region in TOWNS_GRIDS for row in check(region)])


def check(region):
    raster = official(region)
    west, _, east, north, _ = TOWNS_GRIDS[region]
    width = (east - west) // CELL
    km2 = array.array("f")
    km2.frombytes((towns_work(region) / "km2.bin").read_bytes())
    out, lost, every = [], [], []
    totals = {t: dict.fromkeys(("found", "missing", "match", "extra", "near", "size"), 0)
              for t in THRESHOLDS_KM2}
    # The ten places with most residents come first: those of the first rule.
    for rank, (row, folder, meta) in enumerate(places(region)):
        nx, ny = meta["nx"], meta["ny"]
        i0 = (meta["west_m"] - west) // CELL
        j0 = (north - meta["north_m"]) // CELL
        everywhere = [(x, y) for y in range(ny) for x in range(nx)]

        def at(x, y):
            return (j0 + y) * width + i0 + x

        lines = {t: {c for c in everywhere if km2[at(*c)] >= t} for t in THRESHOLDS_KM2}
        computed = lines[DRAWN_KM2]
        mapped = {c for c in everywhere if raster[at(*c)]}
        blocks_file = (folder / "blocks.u8").read_bytes()
        blocks = {(x, y) for x, y in everywhere if blocks_file[y * nx + x]}
        # The official lines of the whole map, for whoever draws it.
        (folder / "official.u8").write_bytes(bytes(c in mapped for c in everywhere))
        area = grow(blocks, AREA_M) & set(everywhere)
        for t, total in totals.items():
            match, extra, found, missing = compare(lines[t], mapped, area)[TOLERANCES_M[0]]
            total["found"] += found
            total["missing"] += missing
            total["match"] += match
            total["extra"] += extra
            total["near"] += len(grow(lines[t], TOLERANCES_M[0]) & area)
            total["size"] += len(area)
        match, extra, found, missing = compare(computed, mapped, area)[TOLERANCES_M[0]]
        every.append({
            "comuna": row["comuna"], "locality": row["locality"], "place": row["place"],
            "official": found + missing, "found": found, "missing": missing,
            "computed_match": match, "computed_extra": extra, "read_this": NOTE,
        })
        if rank >= 10:
            continue
        # Each official channel the computation does not show, and what the terrain
        # gives it: the largest catchment within 200 m of it, and how far our line is.
        shown = grow(computed, TOLERANCES_M[0])
        for group in channels(mapped & area):
            if mostly_near(group, shown):
                continue
            largest = max(km2[at(x + i, y + j)]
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
    prefix = "" if region == "atacama" else f"{region}-"
    write(f"{prefix}channel-check.csv", out)
    write(f"{prefix}channel-all.csv",
          sorted(every, key=lambda r: (r["comuna"], r["place"], r["locality"])))
    write(f"{prefix}channel-missing.csv",
          sorted(lost, key=lambda r: (r["comuna"], r["place"], -r["cells"])))
    rows = [{"region": region, "threshold_km2": t, "official_found": v["found"],
             "official_missing": v["missing"], "computed_match": v["match"],
             "computed_extra": v["extra"],
             "area_within_200_m_percent": round(100 * v["near"] / v["size"]),
             "read_this": NOTE} for t, v in totals.items()]
    for row in rows:
        print(*list(row.values())[:-1])
    return rows


if __name__ == "__main__":
    main()
