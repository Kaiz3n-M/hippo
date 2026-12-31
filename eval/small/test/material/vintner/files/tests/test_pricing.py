import unittest

from vintner import pricing


def lot(price):
    return {"id": "X", "price": price}


class PricingTest(unittest.TestCase):
    def test_small_order_pays_full_price(self):
        result = pricing.case_total([(lot(10.0), 6)])
        self.assertEqual(result["total"], 60.0)

    def test_twelve_bottles_get_the_discount(self):
        result = pricing.case_total([(lot(10.0), 6), (lot(20.0), 6)])
        self.assertEqual(result["discount"], 9.0)

    def test_zero_quantity_is_refused(self):
        with self.assertRaises(ValueError):
            pricing.case_total([(lot(10.0), 0)])
