import unittest

from bobbin.layout import cut_list, plan
from bobbin.pieces import Piece
from bobbin.printing import grid
from bobbin.shopping import spools
from bobbin.yardage import cloth_needed

PLAIN = {"fibre": "wool", "width_cm": 104, "nap": False, "repeat_cm": 0}


class LayoutTest(unittest.TestCase):
    def test_pieces_stay_off_the_selvedge(self):
        placed, _ = plan([Piece("a", 60, 20, count=2)], PLAIN)
        self.assertTrue(all(p.x >= 2 and p.x + p.width <= 102 for p in placed))

    def test_nap_cloth_refuses_to_turn(self):
        with self.assertRaises(ValueError):
            plan([Piece("long", 120, 10)], dict(PLAIN, nap=True))

    def test_wool_is_rounded_up(self):
        self.assertEqual(cloth_needed([Piece("a", 50, 61)], PLAIN), 70)

    def test_cotton_gets_shrinkage(self):
        cotton = dict(PLAIN, fibre="cotton")
        self.assertEqual(cloth_needed([Piece("a", 50, 100)], cotton), 110)

    def test_cut_list_counts(self):
        self.assertEqual(cut_list([Piece("cuff", 10, 8, count=4)]), [("cuff", 4)])


class ExtraTest(unittest.TestCase):
    def test_small_piece_is_one_sheet(self):
        self.assertEqual(grid(Piece("a", 10, 10)), (1, 1))

    def test_thread(self):
        self.assertEqual(spools(210), 2)


if __name__ == "__main__":
    unittest.main()
