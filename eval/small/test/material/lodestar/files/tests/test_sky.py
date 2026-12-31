import unittest
from datetime import datetime, timezone

from lodestar import sky

WHEN = datetime(2026, 3, 14, 22, 0, tzinfo=timezone.utc)


class SkyTest(unittest.TestCase):
    def test_pole_star_altitude_is_latitude(self):
        alt, _ = sky.alt_az(2.5, 89.99, WHEN, 51.2, -1.1)
        self.assertAlmostEqual(alt, 51.2, delta=0.1)

    def test_transit_has_zero_hour_angle(self):
        moment = sky.transit_utc(13.5, -1.1, WHEN)
        self.assertAlmostEqual(sky.hour_angle(13.5, moment, -1.1), 0.0, delta=0.01)

    def test_separation_of_same_point(self):
        self.assertAlmostEqual(sky.separation(5.0, 10.0, 5.0, 10.0), 0.0, delta=0.001)
