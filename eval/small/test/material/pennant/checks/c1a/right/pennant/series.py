"""Series table: points per race, dropped races and ties."""

import math

from pennant.race import race_points


def discards_for(races_sailed, discard_after):
    """How many races each boat drops after this many races."""
    drop = 0
    for sailed, count in discard_after:
        if races_sailed >= sailed:
            drop = max(drop, count)
    return drop


def with_duties(results_by_race, per_race, entrants):
    """Give race officers their duty score; return the indexes per boat."""
    duties = {boat: [] for boat in entrants}
    for index, results in enumerate(results_by_race):
        for row in results:
            if row.get("code") == "OOD":
                duties[row["boat"]].append(index)
    for boat, indexes in duties.items():
        if not indexes:
            continue
        sailed = []
        for index, results in enumerate(results_by_race):
            if index in indexes:
                continue
            if any(r["boat"] == boat and not r.get("code") for r in results):
                sailed.append(per_race[index][boat])
        used = indexes[:2]
        for index in used:
            if sailed:
                per_race[index][boat] = math.ceil(sum(sailed) / len(sailed))
        duties[boat] = used
    return duties


def counted(scores, drop, keep=()):
    """Return the indexes of the scores that are dropped."""
    worst_first = sorted(range(len(scores)), key=lambda i: (-scores[i], i))
    worst_first = [i for i in worst_first if i not in keep]
    return set(worst_first[:drop])


def series_table(series, races, entrants, boats, yardsticks):
    """Return the standings, leader first.

    races is a list of result lists, in the order sailed. Each row of the
    table has place, boat, scores, dropped (indexes) and total.
    """
    if not races:
        return []
    per_race = [race_points(r, entrants, boats, yardsticks) for r in races]
    duties = with_duties(races, per_race, entrants)
    drop = discards_for(len(races), series["discard_after"])

    rows = []
    for boat in entrants:
        scores = [points[boat] for points in per_race]
        dropped = counted(scores, drop, duties[boat])
        total = sum(s for i, s in enumerate(scores) if i not in dropped)
        rows.append({"boat": boat, "scores": scores,
                     "dropped": sorted(dropped), "total": total})

    rows.sort(key=lambda row: (row["total"], sorted(row["scores"]), row["boat"]))
    previous = None
    for index, row in enumerate(rows, 1):
        key = (row["total"], sorted(row["scores"]))
        if previous and previous[0] == key:
            row["place"] = previous[1]
        else:
            row["place"] = index
            previous = (key, index)
    return rows
