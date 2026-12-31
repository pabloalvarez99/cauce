"""water_count refuses a rain or an inflow that cannot be, instead of adding it."""
import unittest

from water_count import total


class Total(unittest.TestCase):
    def test_a_negative_or_missing_figure_stops_with_its_name_and_hour(self):
        for value, trapezoid in (("mm_h", False), ("m3_s", True)):
            for wrong in (-5.0, float("nan"), float("inf")):
                knots = [{"t_s": 0, value: 1.0}, {"t_s": 5400, value: wrong}]
                with self.assertRaises(SystemExit) as stop:
                    total(knots, 7200, value, trapezoid)
                self.assertIn(f"{value} at hour 1.5", str(stop.exception))

    def test_zero_and_positive_figures_add_as_before(self):
        knots = [{"t_s": 0, "mm_h": 0.0}, {"t_s": 3600, "mm_h": 2.0}]
        self.assertEqual(total(knots, 7200, "mm_h", False), 7200.0)


if __name__ == "__main__":
    unittest.main()
