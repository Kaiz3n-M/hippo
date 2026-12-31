import unittest

from sextant.punches import check_card
from sextant.timing import best_splits, format_time, running_time, splits

ENTRY = {"name": "Ada Lind", "club": "Fjell", "card": 7}
CARD = {"card": 7, "start": 36005, "finish": 36400,
        "punches": [[31, 36100], [99, 36150], [100, 36370]]}


class TimingTests(unittest.TestCase):
    def test_extra_punch_is_ignored(self):
        self.assertEqual(check_card(CARD, [31, 100])[0], "ok")

    def test_judge_can_accept_a_missing_control(self):
        self.assertEqual(check_card(CARD, [31, 45, 100])[0], "mp")
        self.assertEqual(check_card(CARD, [31, 45, 100], accepted=[45])[0], "ok")

    def test_time_and_splits(self):
        self.assertEqual(running_time(ENTRY, CARD), 395)
        self.assertEqual(splits(ENTRY, CARD, [31, 100]), [95, 270, 30])
        self.assertEqual(best_splits([[95, None, 30], [99, 260, 28]]), [95, 260, 28])

    def test_format(self):
        self.assertEqual(format_time(4992), "83:12")
        self.assertEqual(format_time(None), "-")


if __name__ == "__main__":
    unittest.main()
