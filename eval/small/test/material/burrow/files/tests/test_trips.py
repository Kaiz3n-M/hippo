import unittest
from datetime import datetime

from burrow.trips import Trip, callout_time, expected_out, problems, public_entry


def trip(**changes):
    values = dict(cave="Hollin Pot", party=["Ana Bell", "Cy Dunn", "Eve Fox"],
                  surface_contact="Gil Hart",
                  entry=datetime(2026, 7, 4, 9, 0), planned_hours=6)
    values.update(changes)
    return Trip(**values)


class TripTest(unittest.TestCase):
    def test_contact_must_stay_out(self):
        self.assertEqual(problems(trip()), [])
        self.assertIn("surface contact is in the party",
                      problems(trip(surface_contact="Cy Dunn")))

    def test_callout_follows_expected_out(self):
        self.assertGreater(callout_time(trip()), expected_out(trip()))

    def test_public_entry_hides_names(self):
        entry = public_entry(trip(unnamed=["Eve Fox"]))
        self.assertEqual(entry["party"], ["A.B.", "C.D.", "guest"])


if __name__ == "__main__":
    unittest.main()
