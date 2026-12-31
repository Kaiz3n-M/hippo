import unittest

from quarry.orders import Order, advance, cancel, ready_date


def signed(**extra):
    order = advance(Order("o1", "Harbin", 1000, 600, **extra), "ordered")
    return advance(order, "signed", "2027-04-02")


class OrdersTest(unittest.TestCase):
    def test_no_sawing_without_signature(self):
        order = advance(Order("o1", "Harbin", 1000, 600), "ordered")
        with self.assertRaises(ValueError):
            advance(order, "cut")

    def test_ready_date_skips_weekends(self):
        self.assertEqual(ready_date(signed()), "2027-04-16")

    def test_cancel_before_cutting_keeps_the_drawing_fee(self):
        self.assertEqual(cancel(signed()), {"refund": 340, "owed": 0})

    def test_cancel_after_cutting_owes_the_stone(self):
        order = advance(signed(), "cut")
        self.assertEqual(cancel(order), {"refund": 0, "owed": 200})


if __name__ == "__main__":
    unittest.main()
