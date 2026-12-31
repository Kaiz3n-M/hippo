import unittest
from datetime import date

from marquee import booking, catalogue, stock


class StockTest(unittest.TestCase):
    def test_wet_canvas_takes_longer(self):
        end = date(2026, 6, 6)
        self.assertEqual(stock.free_from("tent", end), date(2026, 6, 8))
        self.assertEqual(stock.free_from("tent", end, wet=True), date(2026, 6, 10))

    def test_last_frame_of_a_size_is_held(self):
        start = date(2026, 7, 4)
        first = booking.make_booking(
            "B1", ["F612a"], "pennyfield", start, start, [], date(2026, 5, 1))
        self.assertFalse(stock.can_hire("F612b", start, start, [first], date(2026, 5, 1)))
        self.assertTrue(stock.can_hire("F612b", start, start, [first], date(2026, 6, 30)))

    def test_site_override_wins(self):
        self.assertEqual(stock.anchor_for(catalogue.sites()["oakhall"]), "weights")
        self.assertEqual(stock.anchor_for(catalogue.sites()["pennyfield"]), "stakes")


if __name__ == "__main__":
    unittest.main()
