"""Courses and events as they are written in the data files."""

import json

LOWEST_CODE = 31
HIGHEST_CODE = 255
LAST_CONTROL = 100


def validate_course(course):
    """Return a list of problems with one course, empty when it is fine."""
    problems = []
    controls = course.get("controls", [])
    if not controls:
        return ["course has no controls"]
    for code in controls:
        if not LOWEST_CODE <= code <= HIGHEST_CODE:
            problems.append(f"code {code} is outside {LOWEST_CODE}-{HIGHEST_CODE}")
    if controls[-1] != LAST_CONTROL:
        problems.append(f"last control must be {LAST_CONTROL}")
    for before, after in zip(controls, controls[1:]):
        if before == after:
            problems.append(f"control {before} is listed twice in a row")
    if course.get("length_m", 0) <= 0:
        problems.append("length is missing")
    return problems


def load_courses(path):
    """Read the course file; raise ValueError on the first bad course."""
    with open(path, encoding="utf-8") as handle:
        courses = json.load(handle)
    for name, course in courses.items():
        problems = validate_course(course)
        if problems:
            raise ValueError(f"{name}: {problems[0]}")
    return courses


def load_events(path):
    """Read the season's events, sorted by date."""
    with open(path, encoding="utf-8") as handle:
        events = json.load(handle)
    return sorted(events, key=lambda event: event["date"])


def time_limit_seconds(event):
    return event["limit_min"] * 60


def course_for_class(courses, class_name):
    """Find the name of the course that a class runs."""
    for name, course in courses.items():
        if class_name in course["classes"]:
            return name
    raise KeyError(class_name)


def course_summary(courses):
    """Classes, number of controls and length of each course."""
    return {
        name: {
            "classes": list(course["classes"]),
            "controls": len(course["controls"]),
            "length_km": course["length_m"] / 1000,
        }
        for name, course in courses.items()
    }
