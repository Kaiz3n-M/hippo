import unittest
from datetime import date

from tarmac.clashes import find_clashes
from tarmac.notices import load_addresses, notice_by, recipients
from tarmac.permits import Permit
from tarmac.register import as_text, weekly_register
from tarmac.roads import Network


def permit(ref, applicant="Fenland Gas", start=1, end=5, **changes):
    return Permit(
        ref=ref,
        applicant=applicant,
        street=changes.pop("street", "s2"),
        start=date(2026, 6, start),
        end=date(2026, 6, end),
        received=date(2026, 5, 4),
        **changes,
    )


class NetworkTest(unittest.TestCase):
    def setUp(self):
        self.network = Network.load()

    def test_detour_avoids_narrow_and_school_streets(self):
        path, _ = self.network.detour("s2")
        self.assertNotIn("s3", path)
        self.assertNotIn("s8", path)

    def test_no_way_round(self):
        self.assertIsNone(self.network.detour("s2", also_closed=("s4", "s7")))


class ClashTest(unittest.TestCase):
    def test_overlap_on_one_street(self):
        found = find_clashes([permit("P-1"), permit("P-2", "Volta Grid", 4, 9)])
        self.assertEqual(found, [("P-1", "P-2", "s2")])

    def test_different_streets(self):
        other = permit("P-2", "Volta Grid", street="s4")
        self.assertEqual(find_clashes([permit("P-1"), other]), [])


class PaperworkTest(unittest.TestCase):
    def test_letters_go_to_the_closed_street(self):
        found = recipients(permit("P-1"), Network.load(), load_addresses())
        self.assertEqual({row["street"] for row in found}, {"s2"})

    def test_notice_date_is_before_the_start(self):
        self.assertLess(notice_by(permit("P-1")), date(2026, 6, 1))

    def test_register_lists_approved_works(self):
        rows = weekly_register(
            [permit("P-1", status="approved"), permit("P-2")],
            Network.load(),
            date(2026, 6, 3),
        )
        self.assertEqual([row["ref"] for row in rows], ["P-1"])

    def test_empty_register(self):
        self.assertEqual(as_text([]), "No works this week.")


if __name__ == "__main__":
    unittest.main()
