import unittest
from datetime import date

from tarmac.permits import Permit, extend, fee


def permit(**changes):
    values = dict(
        ref="P-1",
        applicant="Fenland Gas",
        street="s1",
        start=date(2026, 6, 1),
        end=date(2026, 6, 7),
        received=date(2026, 4, 20),
    )
    values.update(changes)
    return Permit(**values)


class FeeTest(unittest.TestCase):
    def test_local_street_counts_working_days(self):
        self.assertEqual(fee(permit(), "local"), 260.0)

    def test_main_road_counts_every_day(self):
        self.assertEqual(fee(permit(), "main"), 340.0)

    def test_footway_is_half_the_lane_rate(self):
        self.assertEqual(fee(permit(closure="footway"), "local"), 160.0)

    def test_emergency_is_flat(self):
        self.assertEqual(fee(permit(emergency=True), "main"), 90.0)


class ExtendTest(unittest.TestCase):
    def test_extension_is_counted(self):
        longer = extend(permit(status="approved"), date(2026, 6, 12))
        self.assertEqual(longer.extensions, 1)

    def test_third_extension_is_refused(self):
        with self.assertRaises(ValueError):
            extend(permit(status="approved", extensions=2), date(2026, 6, 12))


if __name__ == "__main__":
    unittest.main()
