"""Members of the service."""

import calendar
import json
from datetime import date, timedelta
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "data"

LEVELS = ["first_aider", "advanced", "leader"]


def load_members(path=DATA / "members.json"):
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


def by_id(members):
    return {member["id"]: member for member in members}


def certificate_valid(member, on):
    """True while the certificate counts on the given date."""
    expires = date.fromisoformat(member["cert_expires"])
    last = calendar.monthrange(expires.year, expires.month)[1]
    return on <= expires.replace(day=last)


def has_level(member, level):
    return LEVELS.index(member["level"]) >= LEVELS.index(level)


def is_driver(member):
    return "driver" in member.get("tickets", [])


def last_duty_date(member, duties, before):
    """Date of the member's latest duty before a date, or None."""
    days = [
        date.fromisoformat(duty["date"])
        for duty in duties
        if duty["status"] != "cancelled" and member["id"] in duty["team"]
    ]
    days = [day for day in days if day < before]
    return max(days) if days else None


def on_reserve(member, duties, today):
    """No duty in the past twelve months, and not newly joined."""
    year_ago = today - timedelta(days=365)
    if date.fromisoformat(member["joined"]) > year_ago:
        return False
    last = last_duty_date(member, duties, today)
    return last is None or last < year_ago


def display_name(member):
    return "{} {}".format(member["first"], member["last"])
