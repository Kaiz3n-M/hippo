"""Duties: events at which the service provides cover."""

import json
from datetime import date, datetime, timedelta

from .members import DATA, has_level

CALL_BEFORE = timedelta(minutes=45)
STAY_AFTER = timedelta(minutes=30)
BIG_EVENT = 500
WATERSIDE_TEAM = 3


def load_duties(path=DATA / "duties.json"):
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


def day_of(duty):
    return date.fromisoformat(duty["date"])


def opening(duty):
    return datetime.fromisoformat(duty["date"] + "T" + duty["opens"])


def closing(duty):
    end = datetime.fromisoformat(duty["date"] + "T" + duty["closes"])
    if end <= opening(duty):
        end += timedelta(days=1)
    return end


def call_time(duty):
    return opening(duty) - CALL_BEFORE


def end_time(duty):
    return closing(duty) + STAY_AFTER


def team_size(duty):
    if duty["venue"] == "Coldharbour regatta":
        return WATERSIDE_TEAM
    return WATERSIDE_TEAM


def needs_leader(duty):
    return duty["expected"] > BIG_EVENT


def open_places(duty, members_by_id):
    """Levels of the places nobody has taken yet."""
    team = [members_by_id[i] for i in duty["team"]]
    free = max(team_size(duty) - len(team), 0)
    places = ["first_aider"] * free
    if places and needs_leader(duty):
        if not any(has_level(member, "leader") for member in team):
            places[0] = "leader"
    return places


def is_covered(duty, members_by_id):
    if open_places(duty, members_by_id):
        return False
    if needs_leader(duty):
        return any(
            has_level(members_by_id[i], "leader") for i in duty["team"])
    return True


def in_month(duties, year, month):
    chosen = [
        duty for duty in duties
        if (day_of(duty).year, day_of(duty).month) == (year, month)
    ]
    return sorted(chosen, key=opening)


def staffing(duty, members_by_id):
    """Whether the team is enough, and the places still to fill."""
    return {
        "covered": is_covered(duty, members_by_id),
        "missing": open_places(duty, members_by_id),
    }
