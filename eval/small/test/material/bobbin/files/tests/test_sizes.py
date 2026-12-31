import unittest

from bobbin.pieces import load_patterns, pieces_for
from bobbin.sizing import pick_size


class SizeTest(unittest.TestCase):
    def test_top_goes_by_bust(self):
        self.assertEqual(pick_size({"bust": 88, "hip": 104}, "top"), "38")

    def test_skirt_goes_by_hip(self):
        self.assertEqual(pick_size({"bust": 88, "hip": 104}, "skirt"), "44")

    def test_between_sizes_takes_the_larger(self):
        self.assertEqual(pick_size({"bust": 89, "hip": 94}, "top"), "40")

    def test_off_the_chart(self):
        self.assertIsNone(pick_size({"bust": 130, "hip": 130}, "top"))


class PieceTest(unittest.TestCase):
    def test_allowance_is_added_on_both_sides(self):
        front = pieces_for(load_patterns()["WREN"], "34")[0]
        self.assertEqual((front.width, front.height), (26.0, 65.0))

    def test_grading_grows_with_the_size(self):
        small = pieces_for(load_patterns()["TEAL"], "34")[0]
        large = pieces_for(load_patterns()["TEAL"], "38")[0]
        self.assertEqual(large.width - small.width, 2)


if __name__ == "__main__":
    unittest.main()
