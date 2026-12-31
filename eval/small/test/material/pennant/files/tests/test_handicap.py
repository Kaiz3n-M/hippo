import unittest

from pennant.handicap import (corrected_time, elapsed, format_duration,
                              parse_clock)


class HandicapTest(unittest.TestCase):
    def test_parse_clock(self):
        self.assertEqual(parse_clock("1:02:05"), 3725)
        self.assertEqual(parse_clock("45:10"), 2710)

    def test_bad_clock(self):
        with self.assertRaises(ValueError):
            parse_clock("soon")

    def test_elapsed(self):
        self.assertEqual(elapsed("14:00:00", "14:52:30"), 3150)
        with self.assertRaises(ValueError):
            elapsed("14:00:00", "13:59:00")

    def test_correction(self):
        self.assertAlmostEqual(corrected_time(3300, 1100), 3000)

    def test_format(self):
        self.assertEqual(format_duration(3725), "1:02:05")
        self.assertEqual(format_duration(65), "1:05")


if __name__ == "__main__":
    unittest.main()
