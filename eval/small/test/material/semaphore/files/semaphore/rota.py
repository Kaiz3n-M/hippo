"""Filling duties."""

from .duties import day_of
from .members import certificate_valid, has_level


def is_free(member, duty, duties):
    """Answered yes for the date and is not already on a duty that day."""
    if duty["date"] not in member["available"]:
        return False
    return not any(
        other["date"] == duty["date"]
        and other["status"] != "cancelled"
        and member["id"] in other["team"]
        for other in duties)


def suggest(duty, members, duties, level="first_aider"):
    """Members who could take a place of the given level on this duty."""
    day = day_of(duty)
    suitable = [
        member for member in members
        if has_level(member, level)
        and certificate_valid(member, day)
        and is_free(member, duty, duties)
    ]
    return sorted(suitable, key=lambda m: (m["last"], m["first"]))


def assign(duty, member, duties):
    """Return the duty with the member added to its team."""
    if duty["status"] == "cancelled":
        raise ValueError("duty is cancelled")
    if not certificate_valid(member, day_of(duty)):
        raise ValueError("certificate has run out")
    if not is_free(member, duty, duties):
        raise ValueError("member is not free")
    return dict(duty, team=duty["team"] + [member["id"]])


def swap(duty, leaving, coming, duties):
    """Return the duty with one team member replaced by another."""
    if leaving["id"] not in duty["team"]:
        raise ValueError("not on this duty")
    if not has_level(coming, leaving["level"]):
        raise ValueError("replacement holds a lower level")
    without = dict(duty, team=[i for i in duty["team"] if i != leaving["id"]])
    return assign(without, coming, duties)
