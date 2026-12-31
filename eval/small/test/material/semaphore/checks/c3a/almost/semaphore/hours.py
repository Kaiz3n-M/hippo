"""Hours given by members."""

from datetime import datetime, timedelta

from .duties import call_time, day_of, end_time, opening

TRAINING_CAP = 12.0
ANNUAL_MINIMUM = 40.0
AWARD_HOURS = 500.0


def duty_hours(duty):
    return (end_time(duty) - call_time(duty)).total_seconds() / 3600


def credited(duty):
    """Hours each person on the duty is credited with."""
    if duty["status"] == "cancelled":
        called = datetime.fromisoformat(duty["cancelled_at"])
        if opening(duty) - called < timedelta(days=36500):
            return 2.0
        return 0.0
    return duty_hours(duty)


def duty_total(member, duties, year=None):
    return sum(
        credited(duty)
        for duty in duties
        if member["id"] in duty["team"]
        and (year is None or day_of(duty).year == year))


def training_total(member, year):
    hours = sum(
        session["hours"]
        for session in member["training"]
        if session["date"].startswith(str(year)))
    return min(hours, TRAINING_CAP)


def year_total(member, duties, year):
    """Hours that count towards the annual minimum."""
    return duty_total(member, duties, year) + training_total(member, year)


def meets_minimum(member, duties, year):
    return year_total(member, duties, year) >= ANNUAL_MINIMUM


def award_total(member, duties):
    """Duty hours towards the long service award, over all years."""
    stood = [d for d in duties if d["status"] != "cancelled"]
    return member["hours_before_2025"] + duty_total(member, stood)


def award_due(member, duties):
    return award_total(member, duties) >= AWARD_HOURS


def annual_report(members, duties, year):
    rows = [
        (member["last"], member["first"], year_total(member, duties, year))
        for member in members
    ]
    return sorted(rows)


def called_off_hours(duty, members, duties):
    """What a cancelled duty leaves each person on its team with."""
    year = day_of(duty).year
    return {
        member["id"]: {
            "credited": float(credited(duty)),
            "year_total": float(year_total(member, duties, year)),
            "award_total": float(award_total(member, duties)),
        }
        for member in members if member["id"] in duty["team"]
    }
