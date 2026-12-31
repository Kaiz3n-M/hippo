"""Finishing order and points for a single race.

A result is a dict: {"boat": "K14", "elapsed": 3125} for a finisher, or
{"boat": "K14", "code": "DNF"} for a boat without a time.
"""

from pennant.handicap import corrected_time

CODES = ("DNC", "DNS", "DNF", "RET", "DSQ")


def finishing_order(results, boats, yardsticks):
    """Return [(boat id, corrected seconds)] for the finishers, winner first."""
    finishers = [r for r in results if not r.get("code")]
    most = max((r.get("laps", 1) for r in finishers), default=1)
    timed = []
    for row in results:
        if row.get("code"):
            continue
        boat = boats[row["boat"]]
        laps = row.get("laps", 1)
        if laps * 2 < most:
            continue
        time = int(corrected_time(row["elapsed"] * most / laps, yardsticks[boat["class"]]))
        timed.append((row["boat"], time))
    timed.sort(key=lambda item: (item[1], -yardsticks[boats[item[0]]["class"]], item[0]))
    return timed


def race_points(results, entrants, boats, yardsticks):
    """Return {boat id: points} for every entrant of the series."""
    seen = {}
    for row in results:
        if row["boat"] not in entrants:
            raise ValueError(f"{row['boat']} is not entered")
        if row["boat"] in seen:
            raise ValueError(f"{row['boat']} listed twice")
        code = row.get("code")
        if code and code not in CODES:
            raise ValueError(f"unknown code {code}")
        seen[row["boat"]] = row

    penalty = len(entrants) + 1
    points = {boat: penalty for boat in entrants}
    for place, (boat, _) in enumerate(finishing_order(results, boats, yardsticks), 1):
        points[boat] = place
    return points
