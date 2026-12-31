import unittest
from datetime import date

from larder.intake import check_item, net_weight
from larder.packing import band, build_parcel, contents, packing_slip
from larder.stock import on_hand, remove

TODAY = date(2027, 3, 10)


def lot(ident, category, qty, **extra):
    return {"id": ident, "product": f"{category} {ident}",
            "category": category, "qty": qty, "date": "2027-09-01", **extra}


class IntakeTest(unittest.TestCase):
    def test_crates_are_taken_off(self):
        self.assertEqual(net_weight({"gross_kg": 20, "crates": 2}), 16.4)

    def test_old_tin_accepted(self):
        item = {"category": "soup", "date": "2026-12-01"}
        self.assertEqual(check_item(item, TODAY), (True, "ok"))

    def test_seam_dent_refused(self):
        item = {"category": "soup", "date": "2027-12-01",
                "damage": ["seam_dent"]}
        self.assertFalse(check_item(item, TODAY)[0])


class PackingTest(unittest.TestCase):
    def test_bands(self):
        self.assertEqual([band(n) for n in (1, 3, 5, 6)],
                         ["single", "small", "medium", "large"])

    def test_hostel_parcel(self):
        self.assertIn("ready_meal", contents(1, "elm_court"))
        self.assertNotIn("ready_meal", contents(1))

    def test_nut_allergy_and_slip(self):
        household = {"code": "H7", "name": "Okafor", "size": 1,
                     "needs": ["nut_allergy"]}
        lots = [lot("a", "cereal", 2, may_contain_nuts=True)]
        parcel = build_parcel(household, lots)
        self.assertEqual(parcel["missing"]["cereal"], 1)
        self.assertNotIn("Okafor", packing_slip(parcel))

    def test_stock(self):
        lots = [lot("a", "rice", 3), lot("b", "rice", 2)]
        self.assertEqual(on_hand(remove(lots, "a", 1)), {"rice": 4})


if __name__ == "__main__":
    unittest.main()
