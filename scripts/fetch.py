#!/usr/bin/env python3
"""Download the raw inputs listed in DATA.md into $CAUCE_DATA (default: raw-data/).

Standard library only; raster windows are cut with the GDAL command line tools.
Files already present are never downloaded again.

    python3 scripts/fetch.py [dem census soil rain sonde flow sat ...]
"""

import io
import json
import os
import subprocess
import sys
import time
from datetime import date, timedelta
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path

DATA = Path(os.environ.get("CAUCE_DATA", Path(__file__).resolve().parent.parent / "raw-data"))
AGENT = {"User-Agent": "cauce-data/0.1"}

# west, south, east, north
BASINS = {
    "atacama": (-70.75, -28.6, -68.75, -25.6),
    "mataquito": (-72.25, -35.7, -70.25, -34.6),
    # Test basin of HYPOTHESIS.md: elevation and rain only.
    "itata": (-72.9, -37.5, -71.2, -36.5),
}

# Whole regions, for the tables of towns: elevation, and the census 2024 map of
# each (INE, CC BY-SA 4.0). west, south, east, north, and the census region code.
REGIONS = {
    "atacama": ((-71.7, -29.6, -68.2, -25.2), "R03"),
    "antofagasta": ((-70.9, -26.5, -66.8, -20.7), "R02"),
    "coquimbo": ((-71.8, -32.4, -69.7, -28.9), "R04"),
}
CENSUS = "https://storage.googleapis.com/bktdescargascenso2024/Cartografia/GPKG/"


def census_file(code):
    return f"Cartografia_censo2024_{code}.zip"


def tile_names(box):
    """Copernicus DEM tiles that cover a box."""
    west, south, east, north = box
    return [f"Copernicus_DSM_COG_10_S{lat:02d}_00_W{lon:03d}_00_DEM"
            for lat in range(int(-north // 1) + 1, int(-south // 1) + 2)
            for lon in range(int(-east // 1) + 1, int(-west // 1) + 2)]


def get(url, dest, pause=0.5):
    """Fetch url into dest atomically. Returns False on HTTP 404."""
    dest = Path(dest)
    if dest.exists():
        return True
    dest.parent.mkdir(parents=True, exist_ok=True)
    tmp = dest.with_name(dest.name + ".part")
    req = urllib.request.Request(url, headers=AGENT)
    for attempt in range(4):
        try:
            with urllib.request.urlopen(req, timeout=300) as r, open(tmp, "wb") as f:
                expected = r.headers.get("Content-Length")
                while chunk := r.read(1 << 20):
                    f.write(chunk)
            if expected and tmp.stat().st_size != int(expected):
                raise OSError(f"short download: {url}")
            break
        except urllib.error.HTTPError as e:
            tmp.unlink(missing_ok=True)
            if e.code == 404:
                return False
            raise
        except OSError:
            tmp.unlink(missing_ok=True)
            if attempt == 3:
                raise
            time.sleep(10 * (attempt + 1))
    tmp.rename(dest)
    print("got", dest.relative_to(DATA), dest.stat().st_size)
    time.sleep(pause)
    return True


def gdal(dest, *args):
    """Run a GDAL tool whose last argument is the output file."""
    if dest.exists():
        return
    dest.parent.mkdir(parents=True, exist_ok=True)
    tmp = dest.with_name("part-" + dest.name)
    env = dict(os.environ, GDAL_DISABLE_READDIR_ON_OPEN="EMPTY_DIR", GDAL_HTTP_MAX_RETRY="4")
    subprocess.run([*args, str(tmp)], check=True, env=env, stdout=subprocess.DEVNULL)
    tmp.rename(dest)
    print("got", dest.relative_to(DATA), dest.stat().st_size)


def dem():
    base = "https://copernicus-dem-30m.s3.amazonaws.com"
    get(f"{base}/readme.html", DATA / "licenses/copernicus-dem-readme.html")
    for box in (*BASINS.values(), *(box for box, _ in REGIONS.values())):
        for name in tile_names(box):
            if not get(f"{base}/{name}/{name}.tif", DATA / "dem" / f"{name}.tif"):
                print("no tile (sea)", name)


def census():
    for _, code in REGIONS.values():
        get(CENSUS + census_file(code), DATA / "census" / census_file(code))


def soil():
    base = "/vsicurl/https://files.isric.org/soilgrids/latest/data"
    for basin in ("atacama", "mataquito"):
        w, s, e, n = BASINS[basin]
        for prop in ("sand", "clay", "soc", "bdod"):
            for depth in ("0-5cm", "5-15cm", "15-30cm"):
                gdal(
                    DATA / "soil" / basin / f"{prop}_{depth}.tif",
                    "gdalwarp", "-q", "-t_srs", "EPSG:4326", "-te", str(w), str(s), str(e), str(n),
                    "-tr", "0.0025", "0.0025", "-r", "near", "-co", "COMPRESS=DEFLATE",
                    f"{base}/{prop}/{prop}_{depth}_mean.vrt",
                )


def grid_points(w, s, e, n, step=0.25):
    """The 0.25 degree points covering a box, south to north, west to east."""
    w, s = step * (w // step), step * (s // step)
    e, n = -step * (-e // step), -step * (-n // step)
    lats = [s + step * i for i in range(int((n - s) / step) + 1)]
    lons = [w + step * i for i in range(int((e - w) / step) + 1)]
    return [(round(a, 2), round(o, 2)) for a in lats for o in lons]


RAIN = {
    "atacama-2015": ("atacama", "2015-03-23", "2015-03-28", "archive-api.open-meteo.com/v1/archive",
                     "precipitation,rain,snowfall,temperature_2m", "&models=era5"),
    "mataquito-2023-06": ("mataquito", "2023-06-20", "2023-06-27", "archive-api.open-meteo.com/v1/archive",
                          "precipitation,rain,snowfall,temperature_2m", "&models=era5"),
    "mataquito-2023-06-freezing": ("mataquito", "2023-06-20", "2023-06-27",
                                   "historical-forecast-api.open-meteo.com/v1/forecast",
                                   "precipitation,freezing_level_height", ""),
}


# The largest floods at the Licantén gauge (CAMELS-CL, 2000-2017) more than 15
# days apart: day of the highest daily mean discharge, and that discharge, m3/s.
PAST_FLOODS = {
    "2000-07-01": 3331, "2002-08-25": 2672, "2002-08-07": 2435, "2006-07-12": 2053,
    "2001-08-30": 1999, "2005-06-30": 1895, "2008-06-05": 1869, "2001-07-19": 1565,
}
for day in PAST_FLOODS:
    peak = date.fromisoformat(day)
    RAIN[f"past-{day}"] = ("mataquito", str(peak - timedelta(6)), str(peak + timedelta(1)),
                           "archive-api.open-meteo.com/v1/archive", "precipitation", "&models=era5")
# The seven weeks before the 2023 storm: rain and soil water.
RAIN["mataquito-2023-before"] = (
    "mataquito", "2023-05-01", "2023-06-19", "archive-api.open-meteo.com/v1/archive",
    "precipitation,soil_moisture_0_to_7cm,soil_moisture_7_to_28cm,soil_moisture_28_to_100cm",
    "&models=era5")


# CAMELS-CL gauge of the test basin: Itata at Balsa Nueva Aldea.
ITATA_GAUGE = "8135002"


def daily_discharge(gauge):
    """{day: m3/s} from 2000 on, one CAMELS-CL gauge."""
    with zipfile.ZipFile(DATA / "flow" / "2_CAMELScl_streamflow_m3s.zip") as z:
        lines = io.TextIOWrapper(z.open(z.namelist()[0]))
        column = [h.strip('"') for h in next(lines).rstrip("\n").split("\t")].index(gauge)
        series = {}
        for line in lines:
            cells = [c.strip('"').strip() for c in line.rstrip("\n").split("\t")]
            if cells[0] >= "2000" and cells[column] not in ("", "NA"):
                value = float(cells[column])
                # -9999 and its like would be read as a flow, and lower every "before".
                if not 0 <= value < float("inf"):
                    raise ValueError(f"gauge {gauge} on {cells[0]}: {cells[column]!r} is not a flow")
                series[date.fromisoformat(cells[0])] = value
    return series


def largest_floods(gauge, last="2017-12-31", count=8, apart=15):
    """The largest daily means, at least `apart` days from each other, each as
    (day, m3/s, m3/s six days before or None)."""
    series = daily_discharge(gauge)
    chosen = []
    for day in sorted(series, key=lambda d: (-series[d], d)):
        if day <= date.fromisoformat(last) and all(abs((day - c).days) >= apart for c in chosen):
            chosen.append(day)
        if len(chosen) == count:
            break
    return [(d, series[d], series.get(d - timedelta(6))) for d in chosen]


def rain():
    flow()
    windows = dict(RAIN)
    for day, _, _ in largest_floods(ITATA_GAUGE):
        windows[f"itata-{day}"] = ("itata", str(day - timedelta(6)), str(day + timedelta(1)),
                                   "archive-api.open-meteo.com/v1/archive", "precipitation", "&models=era5")
    for name, (basin, start, end, api, hourly, extra) in windows.items():
        points = grid_points(*BASINS[basin])
        for k in range(0, len(points), 40):
            chunk = points[k : k + 40]
            url = (
                f"https://{api}?latitude={','.join(str(p[0]) for p in chunk)}"
                f"&longitude={','.join(str(p[1]) for p in chunk)}"
                f"&start_date={start}&end_date={end}&hourly={hourly}{extra}"
            )
            get(url, DATA / "rain" / name / f"{k // 40:02d}.json", pause=5)


def sonde():
    base = "https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive"
    for station in ("CIM00085442", "CIM00085586"):
        get(f"{base}/access/data-por/{station}-data.txt.zip", DATA / "sonde" / f"{station}.zip")
    get(f"{base}/doc/igra2-readme.txt", DATA / "licenses/igra2-readme.txt")


def flow():
    base = "https://store.pangaea.de/Publications/Alvarez-Garreton-etal_2018"
    for name in ("1_CAMELScl_attributes", "2_CAMELScl_streamflow_m3s", "CAMELScl_catchment_boundaries"):
        get(f"{base}/{name}.zip", DATA / "flow" / f"{name}.zip")


PC = "https://planetarycomputer.microsoft.com/api"

# name: (collection, item ids or a date range, lonlat window, assets)
SCENES = {
    "chanaral-2015": (
        "landsat-c2-l2",
        ["LC08_L2SP_001078_20150220_02_T1", "LC08_L2SP_001078_20150409_02_T1",
         "LC08_L2SP_001078_20150425_02_T1",
         "LE07_L2SP_001078_20150503_02_T1", "LE07_L2SP_001078_20150924_02_T1"],
        (-70.70, -26.45, -70.35, -26.20),
        ("green", "red", "nir08", "swir16", "qa_pixel"),
    ),
    "copiapo-2015": (
        "landsat-c2-l2",
        ["LC08_L2SP_001079_20150220_02_T1", "LC08_L2SP_001079_20150409_02_T1",
         "LC08_L2SP_001079_20150425_02_T1",
         "LE07_L2SP_001079_20150503_02_T1", "LE07_L2SP_001079_20150924_02_T1"],
        (-70.45, -27.46, -70.18, -27.30),
        ("green", "red", "nir08", "swir16", "qa_pixel"),
    ),
    "licanten-2023": (
        "sentinel-1-rtc",
        ["S1A_IW_GRDH_1SDV_20230602T233623_20230602T233650_048813_05DEC9_rtc",
         "S1A_IW_GRDH_1SDV_20230614T233623_20230614T233650_048988_05E424_rtc",
         "S1A_IW_GRDH_1SDV_20230626T233623_20230626T233650_049163_05E973_rtc"],
        (-72.20, -35.10, -71.80, -34.90),
        ("vv", "vh"),
    ),
}


def api_json(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=120) as r:
        return json.load(r)


def sat():
    for name, (collection, items, (w, s, e, n), assets) in SCENES.items():
        token = None
        for item in items:
            missing = [a for a in assets if not (DATA / "sat" / name / f"{item}.{a}.tif").exists()]
            if not missing:
                continue
            token = token or api_json(f"{PC}/sas/v1/token/{collection}")["token"]
            meta = api_json(f"{PC}/stac/v1/collections/{collection}/items/{item}")
            (DATA / "sat" / name).mkdir(parents=True, exist_ok=True)
            (DATA / "sat" / name / f"{item}.json").write_text(json.dumps(meta))
            for asset in missing:
                gdal(
                    DATA / "sat" / name / f"{item}.{asset}.tif",
                    "gdal_translate", "-q", "-projwin", str(w), str(n), str(e), str(s),
                    "-projwin_srs", "EPSG:4326", "-co", "COMPRESS=DEFLATE",
                    f"/vsicurl/{meta['assets'][asset]['href']}?{token}",
                )


def hydro():
    """BCN's river network, to compare the computed lines with (CHANNEL_CHECK.md)."""
    get("https://www.bcn.cl/obtienearchivo?id=repositorio/10221/10402/2/Red_Hidrografica.zip",
        DATA / "hydro" / "bcn" / "Red_Hidrografica.zip")


STEPS = {"hydro": hydro, "dem": dem, "census": census, "soil": soil, "rain": rain, "sonde": sonde, "flow": flow, "sat": sat}

if __name__ == "__main__":
    for step in sys.argv[1:] or STEPS:
        STEPS[step]()
