import os
import unittest

from sextant.courses import course_for_class, load_courses, load_events, validate_course

DATA = os.path.join(os.path.dirname(__file__), "..", "data")


class CourseTests(unittest.TestCase):
    def test_data_files_load(self):
        courses = load_courses(os.path.join(DATA, "courses.json"))
        self.assertEqual(course_for_class(courses, "W40"), "blue")
        events = load_events(os.path.join(DATA, "events.json"))
        self.assertEqual(events[0]["name"], "Heron Wood long")

    def test_low_code_and_wrong_end_are_reported(self):
        problems = validate_course({"controls": [12, 45], "length_m": 900})
        self.assertEqual(len(problems), 2)


if __name__ == "__main__":
    unittest.main()
