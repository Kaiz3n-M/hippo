import unittest

from pennant import load_fleet
from pennant.report import junior_table, standings_text


class ReportTest(unittest.TestCase):
    def setUp(self):
        _, self.boats = load_fleet()
        self.table = [
            {"place": 1, "boat": "K14", "scores": [1, 2], "dropped": [],
             "total": 3},
            {"place": 2, "boat": "K40", "scores": [2, 1], "dropped": [0],
             "total": 3},
        ]

    def test_dropped_in_brackets(self):
        text = standings_text("Spring", self.table, self.boats)
        self.assertIn("(2) 1", text)

    def test_empty(self):
        self.assertIn("No races", standings_text("Spring", [], self.boats))

    def test_juniors_only(self):
        rows = junior_table(self.table, self.boats)
        self.assertEqual([(r["place"], r["boat"]) for r in rows], [(1, "K40")])


if __name__ == "__main__":
    unittest.main()
