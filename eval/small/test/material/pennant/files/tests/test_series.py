import unittest

from pennant import load_fleet, load_series
from pennant.race import race_points
from pennant.series import discards_for, series_table


def finish(boat, seconds):
    return {"boat": boat, "elapsed": seconds}


class SeriesTest(unittest.TestCase):
    def setUp(self):
        self.yardsticks, self.boats = load_fleet()
        self.entrants = ["K14", "K31", "K57"]

    def test_points_for_non_finisher(self):
        results = [finish("K14", 3000), finish("K31", 3100),
                   {"boat": "K57", "code": "DNF"}]
        points = race_points(results, self.entrants, self.boats,
                             self.yardsticks)
        self.assertEqual(points, {"K14": 1, "K31": 2, "K57": 4})

    def test_discard_steps(self):
        steps = load_series("spring-sunday")["discard_after"]
        self.assertEqual(discards_for(4, steps), 0)
        self.assertEqual(discards_for(5, steps), 1)
        self.assertEqual(discards_for(10, steps), 2)

    def test_table_order(self):
        races = [[finish("K14", 3000), finish("K31", 3100),
                  finish("K57", 3200)]] * 2
        table = series_table(load_series("spring-sunday"), races,
                             self.entrants, self.boats, self.yardsticks)
        self.assertEqual([row["boat"] for row in table], ["K14", "K31", "K57"])
        self.assertEqual(table[0]["total"], 2)


if __name__ == "__main__":
    unittest.main()
