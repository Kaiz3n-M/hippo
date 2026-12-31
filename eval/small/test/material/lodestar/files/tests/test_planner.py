import unittest
from datetime import date, datetime, timezone

from lodestar import frames, log, planner

SITE = {"lat_deg": 51.21, "lon_deg": -1.14, "min_alt_deg": 25}
START = datetime(2026, 3, 14, 20, 0, tzinfo=timezone.utc)
END = datetime(2026, 3, 15, 1, 0, tzinfo=timezone.utc)


class PlannerTest(unittest.TestCase):
    def setUp(self):
        self.targets = planner.load_targets("data/targets.csv")

    def test_blocks_do_not_overlap(self):
        blocks = planner.plan_night(self.targets, SITE, START, END)
        self.assertTrue(blocks)
        for first, second in zip(blocks, blocks[1:]):
            self.assertLessEqual(first["end"], second["start"])

    def test_school_night_caps_exposure(self):
        m51 = self.targets[0]
        self.assertEqual(frames.exposure_for(m51, "school"), 60)
        self.assertEqual(frames.exposure_for(m51), 180)

    def test_frame_name_keeps_evening_date(self):
        taken = datetime(2026, 3, 15, 0, 40, tzinfo=timezone.utc)
        self.assertEqual(frames.frame_name("M 51", "L", taken, 7),
                         "M51_L_20260314_007.fits")

    def test_seen_tonight_is_not_listed(self):
        entries = [log.parse_entry({"date": "2026-03-14", "target": "Mira",
                                    "quality": "ok", "note": ""})]
        names = planner.due_variables(self.targets, entries, date(2026, 3, 14))
        self.assertNotIn("Mira", names)
