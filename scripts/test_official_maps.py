"""data/official-maps.csv: one row per document and place."""
import csv
import unittest
from collections import Counter
from pathlib import Path

PATH = Path(__file__).resolve().parent.parent / "data" / "official-maps.csv"


class OfficialMaps(unittest.TestCase):
    def test_no_document_is_listed_twice_for_a_place(self):
        with open(PATH, newline="", encoding="utf-8") as handle:
            rows = Counter((r["comuna"], r["place"], r["url"]) for r in csv.DictReader(handle) if r["url"])
        self.assertEqual([key for key, count in rows.items() if count > 1], [])


if __name__ == "__main__":
    unittest.main()
