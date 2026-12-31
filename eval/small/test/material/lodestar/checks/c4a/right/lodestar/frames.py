"""Exposures, frames per filter and file names."""

from datetime import timedelta

from . import sky

FILTERS = ("L", "R", "G", "B")
DOWNLOAD_S = 6
SCHOOL_MAX_EXPOSURE_S = 60


def exposure_for(target, night="members"):
    """Sub length in seconds. `night` is "members" or "school"."""
    if night == "school":
        return min(target["exposure_s"], SCHOOL_MAX_EXPOSURE_S)
    return target["exposure_s"]


def filter_plan(target, start, minutes, site, night="members"):
    """Frames per filter for a block beginning at `start` (UTC).

    Returns a list of (filter, count) in the order the wheel takes them.
    """
    exposure = exposure_for(target, night)
    total = int(minutes * 60 // (exposure + DOWNLOAD_S))
    weights = {"L": 4, "R": 2, "G": 2, "B": 3}
    parts = sum(weights.values())
    plan = {name: total * w // parts for name, w in weights.items()}
    plan = {name: count - count % 2 for name, count in plan.items()}
    t = sky.hour_angle(target["ra_h"], start, site["lon_deg"])
    order = ("B", "G", "R", "L") if t > 0 else FILTERS
    return [(name, plan[name]) for name in order]


def evening_date(taken):
    """The date on which the night began; after midnight it is still that one."""
    return (taken - timedelta(hours=12)).date()


def frame_name(target_name, filter_name, taken, seq):
    """File name of one frame, for example M51_L_20260314_007.fits."""
    short = target_name.replace(" ", "")
    return f"{short}_{filter_name}_{evening_date(taken):%Y%m%d}_{seq:03d}.fits"
