"""Texts to members and the sheet that is pinned up."""

from .duties import call_time, day_of, in_month, open_places
from .members import (
    by_id, certificate_valid, display_name, has_level, on_reserve)

SMS_LENGTH = 160


def reminder(duty, member):
    """Reminder text for one person on one duty."""
    text = "Hi {}, you are on duty at {} on {}. Please be there by {}.".format(
        member["first"],
        duty["venue"],
        day_of(duty).strftime("%a %d %b"),
        call_time(duty).strftime("%H:%M"))
    return text[:SMS_LENGTH]


def shortfall_recipients(duty, members, duties, today):
    """Ids of the members to text about the empty places of a duty."""
    places = open_places(duty, by_id(members))
    if not places or duty["status"] == "cancelled":
        return []
    day = day_of(duty)
    return [
        member["id"] for member in members
        if member["id"] not in duty["team"]
        and certificate_valid(member, day)
        and not on_reserve(member, duties, today)
        and any(has_level(member, level) for level in places)
    ]


def hall_sheet(duties, members, year, month):
    """The month's rota as plain text."""
    people = by_id(members)
    lines = ["Duty rota {:02d}/{}".format(month, year), ""]
    for duty in in_month(duties, year, month):
        head = "{}  {}  {}-{}".format(
            day_of(duty).strftime("%a %d"),
            duty["venue"], duty["opens"], duty["closes"])
        if duty["status"] == "cancelled":
            lines.append(head + "  CANCELLED")
            continue
        lines.append(head)
        for member_id in duty["team"]:
            person = people[member_id]
            lines.append("    {} {}.".format(person["first"], person["last"][0]))
        for level in open_places(duty, people):
            lines.append("    __________ " + level)
    return "\n".join(lines)


def noticeboard(duties, members, year, month):
    return hall_sheet(duties, members, year, month)
