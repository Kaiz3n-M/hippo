import unittest

from quarry.cutting import Piece
from quarry.transport import crates, delivery_fee, load_settings, plan_loads, weight

SETTINGS = load_settings()
HEAVY = [(Piece("a", 100, 60), 500), (Piece("b", 100, 60), 500)]


class TransportTest(unittest.TestCase):
    def test_weight_of_a_worktop(self):
        self.assertEqual(weight(Piece("w", 200, 60), 3, 2700), 97.2)

    def test_island_crates_are_lighter(self):
        self.assertEqual(crates(HEAVY, "Skerrow", SETTINGS), [["a"], ["b"]])
        self.assertEqual(crates(HEAVY, "Amsel", SETTINGS), [["a", "b"]])

    def test_everything_light_goes_in_one_load(self):
        self.assertEqual(plan_loads(HEAVY, {"payload_kg": 3500}), [["a", "b"]])

    def test_far_and_over_the_water(self):
        self.assertEqual(delivery_fee(70, "Amsel"), 108)
        self.assertEqual(delivery_fee(30, "Skerrow"), 230)


if __name__ == "__main__":
    unittest.main()
