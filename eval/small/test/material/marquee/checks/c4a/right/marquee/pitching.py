"""Time on site, the wind, and the order of a day."""

import math

from . import catalogue

MINUTES_PER_SQUARE_METRE = 1.5
UNLOAD_MINUTES = 60
DAY_STARTS = 7 * 60 + 30

WIND_LIMITS_KMH = {"pole": 30, "frame": 45}
FORECAST_HOURS = 12


def setup_minutes(tent_ids):
    """Booked time for a pitching, in whole half hours."""
    tents = catalogue.tents()
    work = sum(catalogue.area(tents[t]) for t in tent_ids) * MINUTES_PER_SQUARE_METRE
    return math.ceil((work + UNLOAD_MINUTES) / 30) * 30


def wind_check(tent_id, gust_kmh, forecast_age_hours):
    """'go', 'stop' or 'check-again' for pitching one tent."""
    if forecast_age_hours > FORECAST_HOURS:
        return "check-again"
    limit = WIND_LIMITS_KMH[catalogue.tents()[tent_id]["type"]]
    return "stop" if gust_kmh > limit else "go"


def clock(minutes):
    return f"{minutes // 60:02d}:{minutes % 60:02d}"


def day_plan(jobs):
    """Start times for one crew.

    Each job is a dict with id, type ('pitch' or 'strike'), site and minutes.
    Returns a list of (id, 'HH:MM').
    """
    sites = catalogue.sites()
    now = DAY_STARTS
    plan = []
    for job in sorted(jobs, key=lambda j: (j["type"] != "pitch", j["id"])):
        if sites[job["site"]]["kind"] == "school" and 495 <= now < 555:
            now = 555
        plan.append((job["id"], clock(now)))
        now += job["minutes"] + 45
    return plan
