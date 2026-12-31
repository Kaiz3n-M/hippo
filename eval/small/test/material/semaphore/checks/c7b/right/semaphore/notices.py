"""Texts to members and the sheet that is pinned up."""

from datetime import timedelta

from .duties import call_time, day_of, in_month, open_places
from .hours import year_total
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


def gap_texts(duty, members, duties, today):
    """(id, text) for those to ask about the empty places of a duty."""
    places = open_places(duty, by_id(members))
    if not places or duty["status"] == "cancelled":
        return []
    day = day_of(duty)
    if (day - today).days > 10:
        return []
    chosen = [
        member for member in members
        if member["id"] not in duty["team"]
        and certificate_valid(member, day)
        and not on_reserve(member, duties, today)
        and any(has_level(member, level) for level in places)
    ]
    monday = day - timedelta(days=day.weekday())
    busy = {
        i for other in duties
        if other["status"] != "cancelled"
        and 0 <= (day_of(other) - monday).days <= 6
        for i in other["team"]
    }
    chosen = [m for m in chosen if m["id"] not in busy]
    chosen.sort(key=lambda m: year_total(m, [
        d for d in duties if day_of(d) < today], today.year))
    chosen = chosen[:8]
    text = "Hi {}, can you help at {} on {}? Reply yes or no."
    return [
        (m["id"], text.format(
            m["first"], duty["venue"], day.strftime("%a %d %b"))[:SMS_LENGTH])
        for m in chosen
    ]


def shortfall_recipients(duty, members, duties, today):
    """Ids of the members to text about the empty places of a duty."""
    return [i for i, _ in gap_texts(duty, members, duties, today)]


def noticeboard(duties, members, year, month):
    """The month's rota as plain text."""
    people = by_id(members)
    lines = ["Duty rota {:02d}/{}".format(month, year), ""]
    for duty in in_month(duties, year, month):
        if duty["status"] == "cancelled":
            continue
        lines.append("{}  {}  {}-{}".format(
            day_of(duty).strftime("%a %d"),
            duty["venue"], duty["opens"], duty["closes"]))
        for member_id in duty["team"]:
            lines.append("    " + display_name(people[member_id]))
        for _ in open_places(duty, people):
            lines.append("    (vacant)")
    return "\n".join(lines)
