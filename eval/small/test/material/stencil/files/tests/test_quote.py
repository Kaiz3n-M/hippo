import unittest

from stencil.job import Job, Piece
from stencil.quote import quote


class QuoteTest(unittest.TestCase):
    def test_vat_and_fitting(self):
        job = Job("x", [Piece("fascia", "composite", 3, 2000, 1000),
                        Piece("panel", "composite", 3, 500, 500)],
                  fitting_hours=1)
        result = quote(job)
        self.assertEqual(result["goods"], 95.0)
        self.assertEqual(result["net"], 135.0)
        self.assertEqual(result["total"], 162.0)


if __name__ == "__main__":
    unittest.main()
