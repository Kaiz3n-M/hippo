import unittest

from vintner import cellar, delivery


class DeliveryTest(unittest.TestCase):
    def setUp(self):
        self.lots = cellar.load_lots()
        self.customers = delivery.load_customers()

    def test_hotel_note_has_no_prices(self):
        text = delivery.delivery_note(self.customers["C01"], [(self.lots[2], 12)])
        self.assertNotIn("EUR", text)
        self.assertIn("Bottles: 12", text)

    def test_other_notes_show_prices(self):
        text = delivery.delivery_note(self.customers["C04"], [(self.lots[2], 2)])
        self.assertIn("Order value: EUR 32.00", text)
