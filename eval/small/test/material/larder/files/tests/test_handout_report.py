import unittest
from datetime import date

from larder.handout import assign_slots, check_visit, unpack_uncollected
from larder.report import monthly_summary, summary_text


class HandoutTest(unittest.TestCase):
    def test_voucher_expires(self):
        visits = [{"code": "H1", "date": None, "source": "gp",
                   "issued": "2027-03-01"}]
        house = {"code": "H1"}
        self.assertTrue(check_visit(house, visits, date(2027, 3, 15))["ok"])
        self.assertFalse(check_visit(house, visits, date(2027, 3, 16))["ok"])

    def test_step_free_first(self):
        houses = [{"code": "A"}, {"code": "B", "needs": ["step_free"]}]
        self.assertEqual(assign_slots(houses)[0], ("B", "10:00"))

    def test_bread_is_composted(self):
        parcel = {"lines": [{"category": "bread"}, {"category": "rice"}]}
        self.assertEqual(len(unpack_uncollected(parcel, 2)["compost"]), 1)


class ReportTest(unittest.TestCase):
    def test_month(self):
        visits = [{"code": "H1", "date": "2027-03-04"}]
        donations = [{"date": "2027-03-02", "gross_kg": 13.8, "crates": 1}]
        result = monthly_summary("2027-03", visits, {"H1": {"size": 3}},
                                 donations)
        self.assertEqual(result["people"], 3)
        self.assertIn("12 kg", summary_text(result))


if __name__ == "__main__":
    unittest.main()
