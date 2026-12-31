import unittest

from sextant.export import export_results
from sextant.results import club_table, rank_class


def card(number, finish):
    return {"card": number, "start": 0, "finish": finish, "punches": [[100, 50]]}


ENTRIES = [
    {"name": "Bo Ek", "club": "Fjell", "card": 1},
    {"name": "Cai Holm", "club": "Myr", "card": 2},
    {"name": "Di Ravn", "club": "Myr", "card": 3},
]


class ResultTests(unittest.TestCase):
    def test_ties_and_non_starters(self):
        rows = rank_class(ENTRIES, {1: card(1, 90), 2: card(2, 90)}, [100])
        self.assertEqual([r["place"] for r in rows], [1, 1, None])
        self.assertEqual(club_table({"M21": rows})["Myr"], {"starts": 1, "finished": 1})

    def test_export_lines(self):
        rows = rank_class(ENTRIES[:1], {1: card(1, 90)}, [100])
        text = export_results({"M21": rows})
        self.assertIn("M21;1;EK Bo;Fjell;1:30;ok", text)


if __name__ == "__main__":
    unittest.main()
