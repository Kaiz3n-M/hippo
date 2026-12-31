import unittest

from stencil.northgate import batch, plate_holes


class NorthgateTest(unittest.TestCase):
    def test_holes(self):
        self.assertEqual(plate_holes()[0], (25, 25))
        self.assertEqual(plate_holes()[3], (175, 125))

    def test_one_side_of_a_street(self):
        labels = [p["piece"].label for p in batch(1, 7)]
        self.assertEqual(labels, ["plate 1", "plate 3", "plate 5", "plate 7"])


if __name__ == "__main__":
    unittest.main()
