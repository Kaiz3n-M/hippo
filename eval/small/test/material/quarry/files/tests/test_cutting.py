import unittest

from quarry.cutting import Piece, lay_out, leftovers
from quarry.stock import Slab, choose_slab, mark_cut

SLAB = Slab("G1", "granite", 3, 300, 180, "B7", "2027-02-01")
SMALL = Slab("G2", "granite", 3, 200, 100, "B9", "2027-03-01")


class CuttingTest(unittest.TestCase):
    def test_kerf_lies_between_neighbours(self):
        placed, left = lay_out(SLAB, [Piece("a", 100, 60), Piece("b", 100, 60)])
        self.assertEqual(left, [])
        self.assertEqual(placed[0][1], 0.0)
        self.assertAlmostEqual(placed[1][1], 100.4)

    def test_too_big_stays_off(self):
        placed, left = lay_out(SMALL, [Piece("a", 199, 60)])
        self.assertEqual(placed, [])
        self.assertEqual(len(left), 1)

    def test_leftovers_of_an_empty_slab(self):
        self.assertEqual(leftovers(SMALL, []), [(196.0, 96.0)])

    def test_smallest_slab_that_fits(self):
        found = choose_slab([SLAB, SMALL], "granite", 3, 150, 60)
        self.assertEqual(found.id, "G2")

    def test_cut_slab_is_not_offered_again(self):
        rack = mark_cut([SLAB, SMALL], "G2")
        self.assertEqual(choose_slab(rack, "granite", 3, 150, 60).id, "G1")


if __name__ == "__main__":
    unittest.main()
