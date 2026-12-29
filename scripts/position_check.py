#!/usr/bin/env python3
"""Is BCN's river network where it says? The protocol is in POSITION_CHECK.md.

    position_check.py chips    draw the 20 points and cut their satellite chips
    position_check.py report   compare data/checks/position-readings.csv with the lines

Needs the official network prepared by `channel_check.py --raster`, the GDAL
command line tools and Pillow.
"""
import array
import csv
import json
import math
import os
import random
import statistics
import subprocess
import sys
import urllib.request
from pathlib import Path

from PIL import Image, ImageDraw

SEED = 20261229
SAMPLE, NEAR_M, STEP_M = 20, 500, 10
CHIP_M, ZOOM, HALF_M, SHIFT_M = 800, 8, 300, 150
ROOT = Path(__file__).resolve().parent.parent
DATA = Path(os.environ.get("CAUCE_DATA", ROOT / "raw-data"))
OUT = DATA / "sat" / "position-check"
READINGS = ROOT / "data" / "checks" / "position-readings.csv"
RESULT = ROOT / "data" / "checks" / "position.csv"
STAC = "https://earth-search.aws.element84.com/v1/search"


def blocks():
    """Centres of the 90 m cells that hold a census block of a listed place."""
    for meta in sorted((ROOT / "data" / "towns").glob("maps*/*/meta.json")):
        m = json.loads(meta.read_text())
        nx, cell = m["nx"], m["cell_m"]
        for k, v in enumerate((meta.parent / "blocks.u8").read_bytes()):
            if v == 1:
                yield (m["west_m"] + (k % nx + 0.5) * cell,
                       m["north_m"] - (k // nx + 0.5) * cell, m["comuna"], m["place"])


def official():
    path = OUT / "bcn.geojson"
    if not path.exists():
        subprocess.run(["ogr2ogr", "-f", "GeoJSON", "-preserve_fid", str(path),
                        str(DATA / "work" / "hydro" / "bcn.gpkg"), "-spat", "200000", "6400000", "740000",
                        "7720000"], check=True)
    with path.open() as f:
        for feature in json.load(f)["features"]:
            g = feature["geometry"]
            if g:
                parts = g["coordinates"] if g["type"] == "MultiLineString" else [g["coordinates"]]
                yield feature["id"], [[(p[0], p[1]) for p in part] for part in parts]


def sample():
    """20 lines at random among those within 500 m of a block, one point on each."""
    near = {}
    for x, y, comuna, place in blocks():
        near.setdefault((int(x // NEAR_M), int(y // NEAR_M)), []).append((x, y, comuna, place))

    def close(x, y):
        i, j = int(x // NEAR_M), int(y // NEAR_M)
        for di in (-1, 0, 1):
            for dj in (-1, 0, 1):
                for bx, by, comuna, place in near.get((i + di, j + dj), ()):
                    if math.hypot(bx - x, by - y) <= NEAR_M:
                        return comuna, place
        return None

    universe = {}
    for fid, parts in official():
        for part in parts:
            for (x0, y0), (x1, y1) in zip(part, part[1:]):
                length = math.hypot(x1 - x0, y1 - y0)
                if length == 0:
                    continue
                ux, uy = (x1 - x0) / length, (y1 - y0) / length
                s = STEP_M / 2
                while s < length:
                    x, y = x0 + s * ux, y0 + s * uy
                    town = close(x, y)
                    if town:
                        universe.setdefault(fid, []).append((x, y, ux, uy, town, part))
                    s += STEP_M
    rng = random.Random(SEED)
    chosen = []
    for fid in rng.sample(sorted(universe), SAMPLE):
        x, y, ux, uy, (comuna, place), part = rng.choice(universe[fid])
        # Direction of the line over the 200 m around the point, where it has them.
        ends = [min(part, key=lambda p: abs(math.hypot(p[0] - x - d * ux, p[1] - y - d * uy)))
                for d in (-100, 100)]
        dx, dy = ends[1][0] - ends[0][0], ends[1][1] - ends[0][1]
        n = math.hypot(dx, dy)
        if n > 0:
            ux, uy = dx / n, dy / n
        chosen.append({"fid": fid, "x": x, "y": y, "nx": -uy, "ny": ux,
                       "shift": rng.uniform(-SHIFT_M, SHIFT_M), "comuna": comuna, "place": place})
    return len(universe), chosen


def scenes(x, y):
    lonlat = subprocess.run(["gdaltransform", "-s_srs", "EPSG:32719", "-t_srs", "EPSG:4326",
                             "-output_xy"], input=f"{x} {y}\n", text=True,
                            capture_output=True, check=True).stdout.split()
    query = {"collections": ["sentinel-2-l2a"], "limit": 20,
             "intersects": {"type": "Point", "coordinates": [float(v) for v in lonlat]},
             "datetime": "2026-01-01T00:00:00Z/2026-12-01T00:00:00Z",
             "query": {"eo:cloud_cover": {"lt": 5}},
             "sortby": [{"field": "properties.eo:cloud_cover", "direction": "asc"},
                        {"field": "properties.datetime", "direction": "desc"}]}
    request = urllib.request.Request(STAC, json.dumps(query).encode(),
                                     {"Content-Type": "application/json",
                                      "User-Agent": "cauce-position-check"})
    with urllib.request.urlopen(request, timeout=60) as r:
        return json.load(r)["features"]


def band(href, box, out):
    subprocess.run(["gdalwarp", "-q", "-overwrite", "-t_srs", "EPSG:32719", "-te",
                    *map(str, box), "-tr", "10", "10", "-r", "bilinear", "-ot", "UInt16",
                    "-of", "ENVI", f"/vsicurl/{href}", str(out)], check=True,
                   env={**os.environ, "GDAL_HTTP_MAX_RETRY": "4", "GDAL_HTTP_RETRY_DELAY": "3"})
    return array.array("H", out.read_bytes())


def picture(bands, size):
    """Three bands, each stretched between its 2nd and 98th percentile."""
    layers = []
    for values in bands:
        ordered = sorted(values)
        low, high = ordered[len(ordered) // 50], ordered[-len(ordered) // 50 - 1]
        scale = 255 / max(high - low, 1)
        layers.append(Image.frombytes(
            "L", (size, size), bytes(int(min(max((v - low) * scale, 0), 255)) for v in values)))
    return Image.merge("RGB", layers).resize((size * ZOOM, size * ZOOM), Image.BICUBIC)


def chips():
    OUT.mkdir(parents=True, exist_ok=True)
    universe, chosen = sample()
    used = []
    size = CHIP_M // 10
    for i, p in enumerate(chosen, 1):
        cx, cy = p["x"] + p["shift"] * p["nx"], p["y"] + p["shift"] * p["ny"]
        box = (cx - CHIP_M / 2, cy - CHIP_M / 2, cx + CHIP_M / 2, cy + CHIP_M / 2)
        for item in scenes(cx, cy):
            a = item["assets"]
            got = {k: band(a[k]["href"], box, OUT / f"{i:02}-{k}.bin")
                   for k in ("red", "green", "blue", "nir")}
            if all(min(v) > 0 for v in got.values()):
                break
        else:
            sys.exit(f"{i}: no clear scene")
        used.append({"n": i, "scene": item["id"], "date": item["properties"]["datetime"][:10],
                     "cloud": item["properties"]["eo:cloud_cover"]})
        both = Image.new("RGB", (2 * size * ZOOM + 10, size * ZOOM), "white")
        for side, names in enumerate((("red", "green", "blue"), ("nir", "red", "green"))):
            img = picture([got[n] for n in names], size)
            draw = ImageDraw.Draw(img)

            def at(t):
                return ((size / 2 + t * p["nx"] / 10) * ZOOM, (size / 2 - t * p["ny"] / 10) * ZOOM)

            for t in range(-HALF_M, HALF_M, 50):
                # Ticks only and a broken line, so that the ground stays visible.
                draw.line([at(t), at(t + 8)], fill=(255, 0, 255), width=2)
            for t in range(-HALF_M, HALF_M + 1, 50):
                x, y = at(t)
                draw.ellipse([x - 2, y - 2, x + 2, y + 2], fill=(255, 0, 255))
                if t % 100 == 0:
                    draw.text((x + 6, y - 6), str(t), fill=(255, 0, 255))
            both.paste(img, (side * (size * ZOOM + 10), 0))
        both.save(OUT / f"{i:02}.png")
    (OUT / "hidden.json").write_text(json.dumps({"universe": universe, "points": chosen}))
    (OUT / "scenes.json").write_text(json.dumps(used))
    print(f"{universe} lines within {NEAR_M} m of a block; {len(used)} chips in {OUT}")


def report():
    hidden = json.loads((OUT / "hidden.json").read_text())
    scenes_used = {s["n"]: s for s in json.loads((OUT / "scenes.json").read_text())}
    rows, seen = [], {}
    with READINGS.open() as f:
        for r in csv.DictReader(f):
            n = int(r["n"])
            p = hidden["points"][n - 1]
            metres = ""
            if r["seen"] != "no":
                metres = round(abs(float(r["offset_m"]) + p["shift"]))
                seen.setdefault(r["seen"], []).append(metres)
            s = scenes_used[n]
            rows.append([n, p["comuna"], p["place"], p["fid"], round(p["x"]), round(p["y"]),
                         r["seen"], metres, s["scene"], s["date"]])
    assert len(rows) == SAMPLE
    with RESULT.open("w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["n", "comuna", "place", "bcn_fid", "x_utm19s", "y_utm19s", "seen",
                    "distance_m", "sentinel2_scene", "date"])
        w.writerows(rows)
    everything = sorted(v for group in seen.values() for v in group)
    for name, values in [*seen.items(), ("all seen", everything)]:
        values = sorted(values)
        print(f"{name}: {len(values)}, median {statistics.median(values):g} m, "
              f"within 30 m {sum(v <= 30 for v in values)}, within 100 m "
              f"{sum(v <= 100 for v in values)}, largest {values[-1]} m")
    print(f"not seen: {SAMPLE - len(everything)}")
    control(hidden["points"])


def control(points):
    """Added after the result was seen: the same readings paired with the hidden
    shifts of other chips, which is what a reader who saw nothing would get."""
    with READINGS.open() as f:
        read = [r for r in csv.DictReader(f) if r["seen"] != "no"]
    offsets = [float(r["offset_m"]) for r in read]
    shifts = [points[int(r["n"]) - 1]["shift"] for r in read]
    observed = statistics.median(abs(a + b) for a, b in zip(offsets, shifts))
    rng, medians = random.Random(1), []
    for _ in range(100_000):
        rng.shuffle(shifts)
        medians.append(statistics.median(abs(a + b) for a, b in zip(offsets, shifts)))
    print(f"control: median {statistics.median(medians):.0f} m by chance, as low as "
          f"{observed:.0f} m in {100 * sum(m <= observed for m in medians) / len(medians):.0f} % of pairings")


if __name__ == "__main__":
    {"chips": chips, "report": report}[sys.argv[1]]()
