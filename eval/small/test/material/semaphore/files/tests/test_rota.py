import unittest
from datetime import date

from semaphore import duties, members, rota


class RotaTest(unittest.TestCase):
    def setUp(self):
        self.members = members.load_members()
        self.people = members.by_id(self.members)
        self.duties = duties.load_duties()
        self.by_id = {duty["id"]: duty for duty in self.duties}

    def test_certificate_lasts_to_end_of_month(self):
        tobias = self.people["M02"]
        self.assertTrue(members.certificate_valid(tobias, date(2026, 5, 31)))
        self.assertFalse(members.certificate_valid(tobias, date(2026, 6, 1)))

    def test_suggestions_are_free_and_qualified(self):
        found = rota.suggest(
            self.by_id["D107"], self.members, self.duties, "leader")
        self.assertEqual([m["id"] for m in found], ["M01"])

    def test_cannot_swap_down(self):
        with self.assertRaises(ValueError):
            rota.swap(self.by_id["D104"], self.people["M01"],
                      self.people["M07"], self.duties)

    def test_regatta_needs_three(self):
        self.assertEqual(duties.team_size(self.by_id["D105"]), 3)
        self.assertFalse(duties.is_covered(self.by_id["D105"], self.people))

    def test_big_duty_asks_for_a_leader(self):
        places = duties.open_places(self.by_id["D107"], self.people)
        self.assertEqual(places, ["leader", "first_aider"])
