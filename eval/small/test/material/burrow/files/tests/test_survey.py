import unittest
from datetime import date

from burrow.survey import Leg, check_backsights, register_station, total_length

DAY = date(2026, 7, 4)


class SurveyTest(unittest.TestCase):
    def test_bad_backsight_is_flagged(self):
        good = Leg("GH.1", "GH.2", 10, 90, 0, DAY, back_compass=271)
        bad = Leg("GH.2", "GH.3", 10, 90, 0, DAY, back_compass=276)
        self.assertEqual(check_backsights([good, bad]), [bad])

    def test_station_numbers_move_on(self):
        used = ["GH.1", "GH.4", "SP.9"]
        self.assertEqual(register_station("GH", used), "GH.5")
        self.assertIn("GH.5", used)

    def test_length_of_flat_legs(self):
        legs = [Leg("GH.1", "GH.2", 12.5, 90, 0, DAY),
                Leg("GH.2", "GH.3", 17.5, 95, 0, DAY),
                Leg("GH.2", "GH.2a", 4.0, 10, 0, DAY, splay=True)]
        self.assertEqual(total_length(legs), 30.0)


if __name__ == "__main__":
    unittest.main()
