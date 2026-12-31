import unittest
from datetime import date, datetime

from burrow.air import Reading, band, import_mk1, mark_calibration, passage_status


class AirTest(unittest.TestCase):
    def test_bands(self):
        self.assertEqual([band(x) for x in (0.4, 1.0, 2.5)],
                         ["open", "no-dig", "closed"])

    def test_mk1_download(self):
        [r] = import_mk1("Sump Passage, 2026-05-03 14:00, 1.6\n")
        self.assertEqual((r.passage, r.percent), ("Sump Passage", 1.3))

    def test_old_calibration_is_marked(self):
        r = Reading("A", 0.5, datetime(2026, 8, 1, 14, 0))
        self.assertTrue(mark_calibration(r, date(2026, 1, 1)).unchecked)

    def test_single_recent_reading(self):
        r = Reading("A", 1.4, datetime(2026, 3, 10, 14, 0))
        self.assertEqual(passage_status("A", [r], datetime(2026, 3, 12)), "no-dig")


if __name__ == "__main__":
    unittest.main()
