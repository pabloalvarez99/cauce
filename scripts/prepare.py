#!/usr/bin/env python3
"""Reproject the downloaded inputs to the raw grids `cauce-scene` reads.

Writes little-endian binary rasters and CSV into $CAUCE_DATA/work/<event>/.
Needs the GDAL command line tools; Python standard library only.
"""

import csv
import io
import json
import math
import zipfile
import subprocess
from pathlib import Path

from fetch import (BASINS, DATA, ITATA_GAUGE, PAST_FLOODS, RAIN, REGIONS, census_file,
                   grid_points, largest_floods, tile_names)

# EPSG:32719. west, south, east, north, cell size (m)
EVENTS = {
    "atacama-2015-chanaral": {
        "basin": (325_080, 7_010_010, 525_060, 7_170_030, 90),
        "scene": (336_000, 7_077_500, 351_000, 7_086_500, 30),
        "soil": "atacama",
        "rain": "atacama-2015",
        "sat": "chanaral-2015",
    },
    "licanten-2023": {
        "basin": (199_980, 6_039_990, 400_050, 6_180_030, 90),
        "scene": (219_000, 6_120_000, 234_000, 6_129_000, 30),
        "rain": "mataquito-2023-06",
        "freezing": "mataquito-2023-06-freezing",
        "sat": "licanten-2023",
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


# Events with a footprint and no computation yet (SCORING.md): scene window only.
FOOTPRINTS = {
    "atacama-2015-copiapo": {"scene": (363_210, 6_965_970, 378_210, 6_974_970, 30),
                             "sat": "copiapo-2015"},
}


def amount(text, where):
    """`text` if it is a number of zero or more. A lost value is `None`, empty or such as -9999,
    and none of these may pass for a dry hour."""
    try:
        value = float(text)
    except (TypeError, ValueError):
        value = math.nan
    if not (math.isfinite(value) and value >= 0):
        raise ValueError(f"{where}: {text!r} is not a number of zero or more")
    return text


def rain_table(name, dest, variable="precipitation", column="precip_mm", basin=None):
    points = []
    for part in sorted((DATA / "rain" / name).glob("*.json")):
        body = json.loads(part.read_text())
        points += body if isinstance(body, list) else [body]
    # Answers come in request order; keep the requested coordinates.
    asked = grid_points(*BASINS[basin or RAIN[name][0]])
    assert len(points) == len(asked), f"{name}: {len(points)} of {len(asked)} points"
    rows = [f"lat,lon,elevation_m,hour,{column}"]
    for (lat, lon), point in zip(asked, points):
        for hour, mm in enumerate(point["hourly"][variable]):
            amount(mm, f"{name}: {variable} at {lat},{lon}, hour {hour}")
            rows.append(f"{lat},{lon},{point['elevation']},{hour},{mm}")
    dest.write_text("\n".join(rows) + "\n")


def discharge_table(work):
    """Daily discharge at the Licanten gauge (CAMELS-CL)."""
    with zipfile.ZipFile(DATA / "flow" / "2_CAMELScl_streamflow_m3s.zip") as z:
        lines = io.TextIOWrapper(z.open(z.namelist()[0]))
        column = [h.strip('"') for h in next(lines).rstrip("\n").split("\t")].index("7123001")
        rows = ["date,m3_s"]
        for line in lines:
            cells = [c.strip('"').strip() for c in line.rstrip("\n").split("\t")]
            if cells[0] >= "2000" and cells[column] not in ("", "NA"):
                amount(cells[column], f"discharge on {cells[0]}")
                rows.append(f"{cells[0]},{cells[column]}")
    (work / "discharge.csv").write_text("\n".join(rows) + "\n")

# UTM 19S grids over whole regions, with the Andes that drain into them.
TOWNS_GRIDS = {
    "atacama": (249930, 6719940, 600030, 7219980, 90),
    "antofagasta": (317700, 7072830, 713520, 7704540, 90),
    "coquimbo": (231930, 6417360, 429480, 6797340, 90),
}


def towns_work(region):
    return DATA / "work" / ("towns" if region == "atacama" else f"towns-{region}")


# Test basin of HYPOTHESIS.md, 90 m, UTM 19S.
ITATA_GRID = (150030, 5842350, 306090, 5960070, 90)


def floods_table(dest, floods):
    rows = ["date,peak_m3_s,six_days_before_m3_s"]
    rows += [f"{d},{q},{'' if before is None else before}" for d, q, before in floods]
    dest.write_text("\n".join(rows) + "\n")


def itata():
    work = DATA / "work" / "itata"
    warp(work / "basin_dem.bin", sorted((DATA / "dem").glob("*.tif")), ITATA_GRID, "average")
    floods = largest_floods(ITATA_GAUGE)
    floods_table(work / "floods.csv", floods)
    # The same rule at Licanten, for the simple method.
    floods_table(work / "mataquito_floods.csv", largest_floods("7123001"))
    for day, _, _ in floods:
        rain_table(f"itata-{day}", work / f"rain_{day}.csv", basin="itata")
    print("prepared", work)


def census_table(source, sql, dest):
    """Query the census map and write the result as tab-separated text."""
    out = subprocess.run(
        ["ogr2ogr", "-f", "CSV", "/vsistdout/", str(source), "-dialect", "sqlite", "-sql", sql],
        check=True, capture_output=True, text=True,
    ).stdout
    rows = csv.reader(io.StringIO(out))
    dest.write_text("".join("\t".join(" ".join(c.split()) for c in r) + "\n" for r in rows))


def towns(region):
    """Elevation and census places for `cauce-scene towns`."""
    work = towns_work(region)
    box, code = REGIONS[region]
    # Only the tiles of this box, so that adding a region does not change another.
    names = set(tile_names(box))
    if region == "atacama":
        names.update(tile_names(BASINS["atacama"]))
    tiles = sorted(p for p in (DATA / "dem").glob("*.tif") if p.stem in names)
    warp(work / "dem.bin", tiles, TOWNS_GRIDS[region], "average")
    census = work / "census"
    source = census / census_file(code).replace(".zip", ".gpkg")
    if not source.exists():
        with zipfile.ZipFile(DATA / "census" / census_file(code)) as z:
            z.extract(source.name, census)
    names = "COMUNA AS comuna, COALESCE(LOCALIDAD, '') AS locality, COALESCE(ENTIDAD, '') AS place, CATEGORIA AS category"
    point = "ST_Transform(ST_PointOnSurface(SHAPE), 32719)"
    # One point per urban or village block: blocks are about a hectare.
    census_table(source, f"SELECT {names}, CAST(n_per AS INTEGER) AS people, ST_X({point}) AS east_m, ST_Y({point}) AS north_m "
                 "FROM Manzanas_CPV24 WHERE n_per > 0 ORDER BY OBJECTID", work / "blocks.tsv")
    # Rural census areas are too large to be a point: keep their outline.
    census_table(source, f"SELECT OBJECTID + 0 AS id, {names}, CAST(n_per AS INTEGER) AS people "
                 "FROM Entidades_CPV24 WHERE n_per > 0 ORDER BY OBJECTID", work / "areas.tsv")
    areas = work / "areas.bin"
    if not areas.exists():
        w, s, e, n, cell = TOWNS_GRIDS[region]
        utm = work / "areas.gpkg"
        utm.unlink(missing_ok=True)
        subprocess.run(
            ["ogr2ogr", "-f", "GPKG", "-t_srs", "EPSG:32719", "-nln", "areas", "-nlt", "MULTIPOLYGON", str(utm), str(source),
             "-dialect", "sqlite", "-sql",
             "SELECT OBJECTID + 0 AS burn, SHAPE FROM Entidades_CPV24 WHERE n_per > 0"],
            check=True,
        )
        subprocess.run(
            ["gdal_rasterize", "-q", "-at", "-a", "burn", "-ot", "UInt16", "-of", "ENVI",
             "-te", str(w), str(s), str(e), str(n), "-tr", str(cell), str(cell), str(utm), str(areas)],
            check=True,
        )
    print("prepared", work)


def images(work, event):
    for tif in sorted((DATA / "sat" / event["sat"]).glob("*.tif")):
        item, band = tif.name.removesuffix(".tif").rsplit(".", 1)
        fields = item.split("_")
        # Landsat: LC08_L2SP_path_date; Sentinel-1: S1A_IW_GRDH_1SDV_datetime.
        sensor = fields[0]
        date = fields[4][:8] if sensor.startswith("S1") else fields[3]
        method = "near" if band == "qa_pixel" else "bilinear"
        # Radar backscatter is a small positive float; Landsat is scaled integers.
        dtype = "Float32" if sensor.startswith("S1") else "UInt16"
        warp(work / f"sat_{date}_{sensor}_{band}.bin", [tif], event["scene"], method, dtype)


def main():
    for name, event in EVENTS.items():
        work = DATA / "work" / name
        tiles = sorted((DATA / "dem").glob("*.tif"))
        warp(work / "basin_dem.bin", tiles, event["basin"], "average")
        warp(work / "scene_dem.bin", tiles, event["scene"], "bilinear")
        for prop in ("sand", "clay") if "soil" in event else ():
            for depth in ("0-5cm", "5-15cm", "15-30cm"):
                tif = DATA / "soil" / event["soil"] / f"{prop}_{depth}.tif"
                if tif.exists():
                    warp(work / f"basin_{prop}_{depth}.bin", [tif], event["basin"], "near")
        images(work, event)
        rain_table(event["rain"], work / "rain.csv")
        if "freezing" in event:
            rain_table(event["freezing"], work / "freezing.csv",
                       "freezing_level_height", "freezing_level_m")
        if name == "licanten-2023":
            # Only for `cauce-scene causes`: past floods and the weeks before.
            for day in PAST_FLOODS:
                rain_table(f"past-{day}", work / f"past_{day}.csv")
            before = "mataquito-2023-before"
            rain_table(before, work / "before.csv")
            for depth in ("0_to_7", "7_to_28", "28_to_100"):
                rain_table(before, work / f"soil_{depth}cm.csv",
                           f"soil_moisture_{depth}cm", "m3_m3")
            discharge_table(work)
        print("prepared", work)
    for name, event in FOOTPRINTS.items():
        work = DATA / "work" / name
        warp(work / "scene_dem.bin", sorted((DATA / "dem").glob("*.tif")), event["scene"],
             "bilinear")
        images(work, event)
    for region in REGIONS:
        towns(region)
    itata()


if __name__ == "__main__":
    main()
