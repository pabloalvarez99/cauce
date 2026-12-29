#!/usr/bin/env python3
"""Reproject the downloaded inputs to the raw grids `cauce-scene` reads.

Writes little-endian binary rasters and CSV into $CAUCE_DATA/work/<event>/.
Needs the GDAL command line tools; Python standard library only.
"""

import json
import subprocess
from pathlib import Path

from fetch import BASINS, DATA, RAIN, grid_points

# EPSG:32719. west, south, east, north, cell size (m)
EVENTS = {
    "atacama-2015-chanaral": {
        "basin": (325_080, 7_010_010, 525_060, 7_170_030, 90),
        "scene": (336_000, 7_077_500, 351_000, 7_086_500, 30),
        "soil": "atacama",
        "rain": "atacama-2015",
        "sat": "chanaral-2015",
    },
}


def warp(dest, sources, grid, resample, dtype="Float32"):
    w, s, e, n, cell = grid
    dest.parent.mkdir(parents=True, exist_ok=True)
    if dest.exists():
        return
    subprocess.run(
        ["gdalwarp", "-q", "-overwrite", "-t_srs", "EPSG:32719", "-te", *map(str, (w, s, e, n)),
         "-tr", str(cell), str(cell), "-r", resample, "-ot", dtype, "-of", "ENVI",
         *map(str, sources), str(dest)],
        check=True,
    )


def rain_table(name, dest):
    points = []
    for part in sorted((DATA / "rain" / name).glob("*.json")):
        body = json.loads(part.read_text())
        points += body if isinstance(body, list) else [body]
    # Answers come in request order; keep the requested coordinates.
    asked = grid_points(*BASINS[RAIN[name][0]])
    assert len(points) == len(asked), f"{name}: {len(points)} of {len(asked)} points"
    rows = ["lat,lon,elevation_m,hour,precip_mm"]
    for (lat, lon), point in zip(asked, points):
        for hour, mm in enumerate(point["hourly"]["precipitation"]):
            rows.append(f"{lat},{lon},{point['elevation']},{hour},{mm}")
    dest.write_text("\n".join(rows) + "\n")


def main():
    for name, event in EVENTS.items():
        work = DATA / "work" / name
        tiles = sorted((DATA / "dem").glob("*.tif"))
        warp(work / "basin_dem.bin", tiles, event["basin"], "average")
        warp(work / "scene_dem.bin", tiles, event["scene"], "bilinear")
        for prop in ("sand", "clay"):
            for depth in ("0-5cm", "5-15cm", "15-30cm"):
                tif = DATA / "soil" / event["soil"] / f"{prop}_{depth}.tif"
                if tif.exists():
                    warp(work / f"basin_{prop}_{depth}.bin", [tif], event["basin"], "near")
        for tif in sorted((DATA / "sat" / event["sat"]).glob("*.tif")):
            item, band = tif.name.removesuffix(".tif").rsplit(".", 1)
            sensor, date = item.split("_")[0], item.split("_")[3]
            method = "near" if band == "qa_pixel" else "bilinear"
            warp(work / f"sat_{date}_{sensor}_{band}.bin", [tif], event["scene"], method, "UInt16")
        rain_table(event["rain"], work / "rain.csv")
        print("prepared", work)


if __name__ == "__main__":
    main()
