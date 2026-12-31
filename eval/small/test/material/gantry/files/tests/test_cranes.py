import unittest

from gantry import cranes, weather


class CraneTests(unittest.TestCase):
    def test_between_points_the_further_counts(self):
        self.assertEqual(cranes.capacity("MY1", 16), 5200)
        self.assertEqual(cranes.capacity("MY1", 60), 0)

    def test_rigging_is_added(self):
        self.assertFalse(cranes.can_carry("MY1", 5000, 25))
        self.assertTrue(cranes.can_carry("MY1", 4700, 25))

    def test_wind_limits(self):
        readings = [(600, 17)]
        self.assertTrue(weather.may_lift("MY1", "general", readings, 605))
        self.assertFalse(weather.may_lift("RS1", "general", readings, 605))
        self.assertFalse(weather.may_lift("MY1", "panels", readings, 605))


if __name__ == "__main__":
    unittest.main()
