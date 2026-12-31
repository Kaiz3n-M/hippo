import unittest
from datetime import date

from marquee import booking, crews, pitching, quotes


class PlanningTest(unittest.TestCase):
    def test_setup_time_is_in_half_hours(self):
        self.assertEqual(pitching.setup_minutes(["F36a"]), 90)

    def test_wind(self):
        self.assertEqual(pitching.wind_check("P912", 35, 2), "stop")
        self.assertEqual(pitching.wind_check("F99a", 35, 2), "go")
        self.assertEqual(pitching.wind_check("F99a", 35, 20), "check-again")

    def test_crew_has_a_lead_first(self):
        crew = crews.pick_crew(["F612a"], {"surface": "grass"})
        self.assertEqual(crew[0], "Ines")

    def test_long_hire(self):
        three = quotes.quote(["F36a"], date(2026, 8, 7), date(2026, 8, 9))
        five = quotes.quote(["F36a"], date(2026, 8, 7), date(2026, 8, 11))
        self.assertEqual(three, 95)
        self.assertEqual(five, 142.5)

    def test_cancel_marks_the_booking(self):
        made = booking.make_booking(
            "B2", ["F99a"], "millyard", date(2026, 9, 5), date(2026, 9, 5), [], date(2026, 6, 1))
        gone = booking.cancel(made, date(2026, 6, 2))
        self.assertEqual(gone["status"], "cancelled")


if __name__ == "__main__":
    unittest.main()
