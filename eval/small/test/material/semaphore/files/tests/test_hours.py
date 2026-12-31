import unittest

from semaphore import duties, hours, members, notices


class HoursTest(unittest.TestCase):
    def setUp(self):
        self.members = members.load_members()
        self.people = members.by_id(self.members)
        self.duties = duties.load_duties()

    def test_hours_run_from_call_time(self):
        self.assertEqual(hours.duty_hours(self.duties[2]), 6.25)

    def test_training_is_capped(self):
        member = dict(self.people["M01"], training=[
            {"date": "2026-01-10", "hours": 20.0}])
        self.assertEqual(hours.training_total(member, 2026), 12.0)

    def test_reminder_gives_call_time(self):
        text = notices.reminder(self.duties[3], self.people["M01"])
        self.assertIn("18:15", text)
        self.assertLessEqual(len(text), 160)

    def test_noticeboard_lists_the_month(self):
        text = notices.noticeboard(self.duties, self.members, 2026, 5)
        self.assertIn("Coldharbour regatta", text)
