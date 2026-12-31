"""Lost or negative rain and flow stop the scripts that read them, instead of passing for dry."""
import datetime
import io
import json
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

import fetch
import prepare
import rain_onset
import water_count

LOST = (None, -9999, -0.1, float("nan"), float("inf"))


class Forcing(unittest.TestCase):
    def setUp(self):
        made = tempfile.TemporaryDirectory()
        self.addCleanup(made.cleanup)
        self.data = Path(made.name)

    def test_a_rain_table_names_the_hour_that_was_lost(self):
        (self.data / "rain" / "storm").mkdir(parents=True)
        dest = self.data / "rain.csv"

        def table(mm):
            body = {"elevation": 5, "hourly": {"precipitation": [0, mm]}}
            (self.data / "rain" / "storm" / "00.json").write_text(json.dumps(body))
            with mock.patch.object(prepare, "DATA", self.data), \
                    mock.patch.object(prepare, "grid_points", return_value=[(-27.0, -70.0)]), \
                    mock.patch.dict(prepare.BASINS, {"here": ()}):
                prepare.rain_table("storm", dest, basin="here")

        table(1.5)
        self.assertIn("-27.0,-70.0,5,1,1.5", dest.read_text())
        dest.unlink()
        for mm in LOST:
            with self.assertRaisesRegex(ValueError, "storm: precipitation at -27.0,-70.0, hour 1"):
                table(mm)
            self.assertFalse(dest.exists())

    def gauge(self, value):
        (self.data / "flow").mkdir(exist_ok=True)
        with zipfile.ZipFile(self.data / "flow" / "2_CAMELScl_streamflow_m3s.zip", "w") as z:
            z.writestr("q.txt", f'"date"\t"7123001"\n"2001-01-01"\t{value}\n"2001-01-02"\tNA\n')

    def test_a_negative_flow_at_the_gauge_stops_both_readers(self):
        with mock.patch.object(prepare, "DATA", self.data), mock.patch.object(fetch, "DATA", self.data):
            self.gauge("12.5")
            self.assertEqual(fetch.daily_discharge("7123001"), {datetime.date(2001, 1, 1): 12.5})
            prepare.discharge_table(self.data)
            self.gauge("-9999")
            with self.assertRaisesRegex(ValueError, "2001-01-01"):
                fetch.daily_discharge("7123001")
            with self.assertRaisesRegex(ValueError, "2001-01-01"):
                prepare.discharge_table(self.data)

    def test_the_mean_rain_does_not_count_a_lost_hour_as_dry(self):
        def point(mm):
            return {"time": ["2015-03-24T00:00", "2015-03-24T01:00"], "rain": [2, mm]}

        self.assertEqual(rain_onset.mean_rain([point(4), point(0)], "storm"), [2, 2])
        for mm in LOST:
            with self.assertRaisesRegex(ValueError, "storm: rain at 2015-03-24T01:00"):
                rain_onset.mean_rain([point(4), point(mm)], "storm")

    def test_the_independent_water_count_refuses_it_too(self):
        def total(mm):
            return water_count.total([{"t_s": 0, "mm_h": 1}, {"t_s": 10, "mm_h": mm}], 20, "mm_h", False)

        self.assertEqual(total(3), 40)
        for mm in LOST:
            with self.assertRaisesRegex(SystemExit, "mm_h at hour 0.00277778"):
                total(mm)


if __name__ == "__main__":
    unittest.main()
