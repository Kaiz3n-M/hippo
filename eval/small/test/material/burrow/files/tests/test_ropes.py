import unittest
from datetime import date

from burrow.rigging import Pitch, pick_rope, rig_plan, rope_needed
from burrow.ropes import Rope, record_use, retired, store_list


def rope(ident, length):
    return Rope(ident, length, date(2022, 4, 1), date(2022, 6, 1),
                measured_length=length)


class RopeTest(unittest.TestCase):
    def test_shock_load_retires_at_once(self):
        r = record_use(rope("R1", 40), date(2026, 5, 1), shock=True)
        self.assertEqual(retired([r], date(2026, 5, 2)), ["R1"])
        self.assertEqual(store_list([r], date(2026, 5, 2)), [])

    def test_measured_rope_is_listed_at_that_length(self):
        rows = store_list([rope("R2", 40)], date(2026, 5, 2))
        self.assertEqual(rows[0]["length"], 40)

    def test_rope_for_a_pitch(self):
        pitch = Pitch("Entrance", 22, rebelays=1)
        self.assertEqual(rope_needed(pitch), 29)
        rows = [{"rope": "A", "length": 50}, {"rope": "B", "length": 30}]
        self.assertEqual(pick_rope(pitch, rows), "B")
        self.assertEqual(rig_plan([pitch, pitch], rows),
                         [("Entrance", "B"), ("Entrance", "A")])


if __name__ == "__main__":
    unittest.main()
