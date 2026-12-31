import unittest

from quarry.cutting import Piece
from quarry.pricing import edge_price, load_rates, quote, stone_price

RATES = load_rates()


class PricingTest(unittest.TestCase):
    def test_small_piece_is_charged_the_minimum(self):
        self.assertEqual(stone_price(Piece("s", 40, 20), "granite", RATES), 52.5)

    def test_edges_round_up_to_ten_cm(self):
        piece = Piece("w", 182, 60, edges=("front",))
        self.assertEqual(edge_price(piece, RATES), 34.2)

    def test_net_is_whole_euros(self):
        result = quote([Piece("w", 182, 61)], "slate", RATES)
        self.assertEqual(result["net"], 184)

    def test_waste_line_only_with_a_slab(self):
        names = [n for n, _ in quote([Piece("w", 100, 60)], "slate", RATES)["lines"]]
        self.assertNotIn("waste", names)


if __name__ == "__main__":
    unittest.main()
