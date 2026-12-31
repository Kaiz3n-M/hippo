"""Lays targets into a night."""

import csv
import json
from datetime import timedelta

from . import sky

BROADBAND_KINDS = ("galaxy", "reflection", "cluster")
MOON_BRIGHT = 0.4
MOON_DISTANCE_DEG = 60.0


def load_targets(path):
    """Read the target list into a list of dicts."""
    targets = []
    with open(path, newline="") as handle:
        for row in csv.DictReader(handle):
            targets.append({
                "name": row["name"],
                "kind": row["kind"],
                "ra_h": float(row["ra_h"]),
                "dec_deg": float(row["dec_deg"]),
                "exposure_s": int(row["exposure_s"]),
                "minutes": int(row["minutes"]),
                "priority": int(row["priority"]),
            })
    return targets


def load_site(path):
    with open(path) as handle:
        return json.load(handle)


def is_up(target, when, site):
    """Is the target high enough at this moment?"""
    alt, _ = sky.alt_az(target["ra_h"], target["dec_deg"], when,
                        site["lat_deg"], site["lon_deg"])
    return alt >= site["min_alt_deg"]


def moon_in_the_way(target, moon, when, site):
    """A bright moon near a broadband target spoils the frames.

    `moon` is a dict with ra_h, dec_deg and illum (0 to 1), or None.
    Narrowband targets are not affected.
    """
    if moon is None or target["kind"] not in BROADBAND_KINDS:
        return False
    if moon["illum"] <= MOON_BRIGHT:
        return False
    alt, _ = sky.alt_az(moon["ra_h"], moon["dec_deg"], when,
                        site["lat_deg"], site["lon_deg"])
    if alt <= 0:
        return False
    distance = sky.separation(target["ra_h"], target["dec_deg"],
                              moon["ra_h"], moon["dec_deg"])
    return distance < MOON_DISTANCE_DEG


def _fits(target, start, end, site, moon):
    middle = start + (end - start) / 2
    return is_up(target, middle, site) and not moon_in_the_way(target, moon, middle, site)


def plan_night(targets, site, start, end, moon=None):
    """Fill the night with blocks, best priority first.

    Returns a list of {"target", "start", "end"} in order of time. Variable
    stars are estimated by eye and are not part of this plan.
    """
    waiting = sorted((t for t in targets if t["kind"] != "variable"),
                     key=lambda t: (t["priority"], t["name"]))
    blocks = []
    cursor = start
    while waiting and cursor < end:
        for target in waiting:
            stop = cursor + timedelta(minutes=target["minutes"])
            if stop <= end and _fits(target, cursor, stop, site, moon):
                transit = sky.transit_utc(target["ra_h"], site["lon_deg"], cursor)
                pieces = [(cursor, stop)]
                if transit < stop:
                    cut = True
                    last = min(end, stop + timedelta(minutes=15))
                    pieces = [(cursor, transit - timedelta(minutes=5)),
                              (transit + timedelta(minutes=10), last)]
                    pieces = [(a, b) for a, b in pieces
                              if b - a >= timedelta(minutes=0) and b > a]
                    stop = max(stop, last)
                for a, b in pieces:
                    blocks.append({"target": target["name"], "start": a, "end": b})
                waiting.remove(target)
                cursor = stop
                break
        else:
            cursor += timedelta(minutes=10)
    return blocks


def due_variables(targets, entries, evening):
    """Names of the variable stars to estimate on the evening of `evening`.

    `entries` come from lodestar.log.read_log, `evening` is a date.
    """
    seen_tonight = {e["target"] for e in entries if e["date"] == evening}
    names = [t["name"] for t in targets
             if t["kind"] == "variable" and t["name"] not in seen_tonight]
    return sorted(names)
