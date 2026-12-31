"""Text for the clubhouse board."""

from pennant import load_series
from pennant.series import series_table


def score_text(score, dropped):
    """A dropped score is shown in brackets."""
    text = f"{score:g}"
    return f"({text})" if dropped else text


def standings_text(title, table, boats):
    """Return the board sheet as one string."""
    lines = [title, "=" * len(title)]
    if not table:
        lines.append("No races sailed yet.")
        return "\n".join(lines) + "\n"
    width = max(len(boats[row["boat"]]["helm"]) for row in table)
    for row in table:
        helm = boats[row["boat"]]["helm"].ljust(width)
        scores = " ".join(
            score_text(score, i in row["dropped"])
            for i, score in enumerate(row["scores"])
        )
        lines.append(f"{row['place']:>2}  {row['boat']:<4} {helm}  "
                     f"{row['total']:>5g}  {scores}")
    return "\n".join(lines) + "\n"


def junior_table(table, boats):
    """The junior trophy: junior helms only, placed among themselves."""
    rows = [dict(row) for row in table if boats[row["boat"]]["junior"]]
    last_total = None
    last_place = 0
    for index, row in enumerate(rows, 1):
        if row["total"] != last_total:
            last_place = index
            last_total = row["total"]
        row["place"] = last_place
    return rows


def number(value):
    return f"{value:.1f}"


def county_file(key, races, entrants, boats, yardsticks):
    """Return (filename, text) for the county website."""
    series = load_series(key)
    table = series_table(series, [r for _, r in races], entrants, boats,
                         yardsticks)
    lines = [";".join(["place", "boat", "helm", "total", "scores"])]
    for row in table:
        if all(not any(r["boat"] == row["boat"] and r.get("code") != "DNC"
                       for r in results) for _, results in races):
            continue
        boat = boats[row["boat"]]
        helm = boat["helm"]
        if boat["junior"]:
            first, last = helm.split(" ", 1)
            helm = f"{first} {last[0]}."
        fields = [str(row["place"]), row["boat"], helm, number(row["total"])]
        fields += [number(score) for score in row["scores"]]
        lines.append(";".join(fields))
    return f"{key}.csv", "\n".join(lines) + "\n"
