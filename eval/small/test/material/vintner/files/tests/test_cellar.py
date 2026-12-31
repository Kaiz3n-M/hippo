import unittest

from vintner import cellar


class CellarTest(unittest.TestCase):
    def setUp(self):
        self.lots = cellar.load_lots()

    def test_owned_bottles_are_not_available(self):
        self.assertEqual(cellar.available(self.lots, "Vieilles Vignes"), 5)

    def test_bins_sort_by_number(self):
        codes = sorted(["B-10", "B-2", "A-11"], key=cellar.bin_key)
        self.assertEqual(codes, ["A-11", "B-2", "B-10"])

    def test_draw_leaves_original_alone(self):
        after = cellar.draw(self.lots, "L03", 6)
        self.assertEqual(after[2]["bottles"], 54)
        self.assertEqual(self.lots[2]["bottles"], 60)

    def test_cannot_draw_more_than_there_is(self):
        with self.assertRaises(ValueError):
            cellar.draw(self.lots, "L04", 6)

    def test_young_lots_are_not_closing(self):
        ids = [lot["id"] for lot in cellar.closing_window(self.lots, 2026)]
        self.assertIn("L01", ids)
        self.assertNotIn("L03", ids)
