import unittest
from datetime import date, datetime

from gantry import bookings, charges, report, sheet


def slot(ident, start, end, **extra):
    return bookings.Booking(ident, "MY1", extra.pop("firm", "Hollis"),
                            datetime(2026, 3, 3, *start),
                            datetime(2026, 3, 3, *end), **extra)


EARLIER = datetime(2026, 2, 27, 10, 0)


class BookingTests(unittest.TestCase):
    def test_a_taken_slot_is_refused(self):
        held = [slot("a", (8, 0), (9, 0))]
        with self.assertRaises(ValueError):
            bookings.request(held, slot("b", (8, 30), (9, 30)), EARLIER)

    def test_a_pour_bumps_with_notice(self):
        held = [slot("a", (10, 0), (11, 0))]
        pour = slot("b", (10, 0), (12, 0), load_kind="concrete")
        bumped = bookings.request(held, pour, datetime(2026, 3, 3, 7, 0))
        self.assertEqual([b.id for b in bumped], ["a"])

    def test_done_slots_are_charged_and_listed(self):
        held = [slot("a", (8, 0), (9, 30), status="done")]
        self.assertEqual(charges.firm_charges(held), {"Hollis": 138.0})
        self.assertEqual(sheet.day_sheet(held, "MY1", date(2026, 3, 3)),
                         ["08:00-09:30 Hollis general"])

    def test_utilisation_of_a_week(self):
        held = [slot("a", (7, 0), (17, 0))]
        result = report.utilisation(held, "MY1", date(2026, 3, 2))
        self.assertEqual(result["percent"], 20.0)


if __name__ == "__main__":
    unittest.main()
