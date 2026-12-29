"""channel_check.py on a small synthetic town: no downloaded data and no GDAL.

The rasters that `official` would build with GDAL are written here by hand.
"""
import array
import contextlib
import csv
import io
import json
import math
import random
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import channel_check as cc

NX, NY, CELL = 40, 30, 90


def brute_grow(cells, radius_m, universe):
    return {c for c in universe
            if any(math.dist(c, other) * CELL <= radius_m for other in cells)}


class Pieces(unittest.TestCase):
    def test_growing_matches_a_search_of_every_cell(self):
        draw = random.Random(1)
        universe = [(x, y) for x in range(-8, 28) for y in range(-8, 28)]
        # 90 and 450 m fall exactly on a cell centre: the radius itself counts.
        for radius in (90, 100, 200, 400, 450, 500):
            for _ in range(20):
                cells = {(draw.randrange(20), draw.randrange(20)) for _ in range(5)}
                self.assertEqual(cc.grow(cells, radius), brute_grow(cells, radius, universe))

    def test_a_channel_is_three_touching_cells_or_more(self):
        three, two = [(0, 0), (1, 1), (2, 1)], [(5, 5), (6, 6)]
        self.assertEqual([sorted(g) for g in cc.channels(three + two)], [three])

    def test_half_of_a_channel_near_is_enough_and_less_is_not(self):
        group = [(0, 0), (1, 0), (2, 0), (3, 0)]
        self.assertFalse(cc.mostly_near(group, set()))
        self.assertFalse(cc.mostly_near(group, set(group[:1])))
        self.assertTrue(cc.mostly_near(group, set(group[:2])))
        self.assertTrue(cc.mostly_near(group, set(group)))


class SmallTown(unittest.TestCase):
    """Computed line on row 15, columns 0 to 24. Official line A on row 16, 90 m
    from it; official line B on row 10, 450 m from it; two stray official cells."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        root = Path(folder.name)
        data, self.towns, work = root / "data", root / "towns", root / "work"
        self.map = self.towns / "maps-test" / "pueblo"
        for path in (data / "work" / "hydro", self.map, work):
            path.mkdir(parents=True)
        self.computed = {(x, 15) for x in range(25)}
        self.line_b = {(x, 10) for x in range(20, 30)}
        self.official = {(x, 16) for x in range(5, 15)} | self.line_b | {(2, 2), (3, 2)}
        km2 = array.array("f", [0] * (NX * NY))
        for x, y in self.computed:
            km2[y * NX + x] = 5
        km2[9 * NX + 22] = 0.7  # what drains next to line B
        (work / "km2.bin").write_bytes(km2.tobytes())
        every = [(x, y) for y in range(NY) for x in range(NX)]
        self.raster = bytes(c in self.official for c in every)
        (data / "work" / "hydro" / "bcn-test.bin").write_bytes(self.raster)
        (data / "work" / "hydro" / "bcn.gpkg").touch()
        blocks = {(10, 15), (25, 12)}
        (self.map / "blocks.u8").write_bytes(bytes(c in blocks for c in every))
        (self.map / "meta.json").write_text(json.dumps({
            "comuna": "C", "locality": "L", "place": "PUEBLO",
            "nx": NX, "ny": NY, "west_m": 0, "north_m": NY * CELL}))
        (self.towns / "test-places.csv").write_text(
            "comuna,locality,place,people\nC,L,PUEBLO,100\n")
        grids = {"test": (0, 0, NX * CELL, NY * CELL, 32719)}
        for name, value in (("DATA", data), ("TOWNS", self.towns),
                            ("TOWNS_GRIDS", grids), ("towns_work", lambda region: work)):
            patch = mock.patch.object(cc, name, value)
            patch.start()
            self.addCleanup(patch.stop)
        with contextlib.redirect_stdout(io.StringIO()):
            self.thresholds = cc.check("test")

    def table(self, name):
        with open(self.towns / name, newline="", encoding="utf-8") as f:
            rows = list(csv.DictReader(f))
        for row in rows:
            del row["read_this"]
        return rows

    def test_one_official_line_is_found_and_one_is_missing(self):
        self.assertEqual(self.table("test-channel-all.csv"), [{
            "comuna": "C", "locality": "L", "place": "PUEBLO", "official": "2",
            "found": "1", "missing": "1", "computed_match": "1", "computed_extra": "1"}])

    def test_each_tolerance_has_its_row(self):
        rows = self.table("test-channel-check.csv")
        self.assertEqual(
            [(r["tolerance_m"], r["computed_match"], r["computed_extra"],
              r["official_covered"], r["official_missing"]) for r in rows],
            [("200", "1", "1", "1", "1"), ("100", "1", "1", "1", "1"),
             ("400", "1", "1", "1", "1")])
        self.assertEqual({(r["computed_line_within_200_m"], r["official_line_within_200_m"])
                          for r in rows}, {("yes", "yes")})

    def test_the_missing_line_and_its_shortest_distances(self):
        shortest = sorted(min(math.dist(a, b) for b in self.computed) for a in self.line_b)
        median = round(shortest[len(shortest) // 2] * CELL)
        self.assertEqual(median, 459)  # one cell past the end of the computed line
        self.assertEqual(self.table("test-channel-missing.csv"), [{
            "comuna": "C", "place": "PUEBLO", "cells": "10",
            "largest_catchment_km2": "0.7",
            "median_distance_to_computed_m": str(median)}])

    def test_a_larger_threshold_draws_no_line(self):
        self.assertEqual(
            [(r["threshold_km2"], r["official_found"], r["official_missing"],
              r["computed_match"], r["computed_extra"]) for r in self.thresholds],
            [(10, 0, 2, 0, 0), (1, 1, 1, 1, 1), (0.3, 1, 1, 1, 1)])

    def test_the_official_layer_of_the_map_is_written(self):
        self.assertEqual((self.map / "official.u8").read_bytes(), self.raster)


if __name__ == "__main__":
    unittest.main()
