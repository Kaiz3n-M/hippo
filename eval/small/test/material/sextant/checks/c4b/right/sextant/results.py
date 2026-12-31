"""Rankings for one class and counts for the clubs."""

from .punches import check_card
from .timing import running_time

STATUS_ORDER = {"ok": 0, "mp": 1, "dnf": 2, "dns": 3}


def runner_result(entry, card, controls, accepted=()):
    """One row of a result list. `card` is None for someone who never read out."""
    row = {
        "name": entry["name"],
        "club": entry["club"],
        "status": "dns",
        "time": None,
    }
    if card is None:
        return row
    if card.get("finish") is None:
        row["status"] = "dnf"
        return row
    row["status"], _ = check_card(card, controls, accepted)
    row["time"] = running_time(entry, card)
    return row


def rank_class(entries, cards, controls, accepted=None):
    """Rows of one class, placed runners first.

    `cards` maps card number to card. `accepted` maps card number to the
    codes the judge has confirmed. Equal times share a place.
    """
    accepted = accepted or {}
    rows = []
    for entry in entries:
        number = entry["card"]
        rows.append(
            runner_result(entry, cards.get(number), controls, accepted.get(number, ()))
        )
    rows.sort(key=lambda row: (STATUS_ORDER[row["status"]], row["time"] or 0, row["name"]))
    place = 0
    last_time = None
    for index, row in enumerate(rows, start=1):
        if row["status"] != "ok":
            row["place"] = None
            continue
        if row["time"] != last_time:
            place = index
            last_time = row["time"]
        row["place"] = place
    return rows


def club_table(rankings):
    """Per club: how many started and how many finished correctly.

    `rankings` maps class name to the rows from rank_class.
    """
    table = {}
    for rows in rankings.values():
        for row in rows:
            club = table.setdefault(row["club"], {"starts": 0, "finished": 0})
            if row["status"] != "dns":
                club["starts"] += 1
            if row["status"] == "ok":
                club["finished"] += 1
    return table


def league_points(rankings):
    """League points of one race: (class, name, club, points) per row."""
    result = []
    for class_name, rows in rankings.items():
        times = [row["time"] for row in rows if row["status"] == "ok"]
        base = 80 if len(times) < 3 else 100
        for row in rows:
            if row["status"] == "ok":
                points = base * min(times) // row["time"]
            elif row["status"] == "mp":
                points = 10
            else:
                points = 0
            result.append((class_name, row["name"], row["club"], points))
    return result
