import unittest

from stencil.lettering import price_lettering


class LetteringTest(unittest.TestCase):
    def test_price_follows_letters_and_film(self):
        self.assertEqual(price_lettering("FARM SHOP OPEN", 100), 10.80)
        self.assertEqual(price_lettering("FARM SHOP OPEN", 100, "reflective"), 19.20)

    def test_unknown_film(self):
        with self.assertRaises(KeyError):
            price_lettering("FARM SHOP OPEN", 100, "gold")


if __name__ == "__main__":
    unittest.main()
