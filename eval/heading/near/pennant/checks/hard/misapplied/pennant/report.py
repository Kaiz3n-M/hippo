"""Text for the clubhouse board."""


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


def clipboard(entrants, boats):
    return [(i, (boats[i]['helm'].split()[0] + ' ' + boats[i]['helm'].split()[-1][0] + '.') if boats[i]['junior'] else boats[i]['helm']) for i in entrants]
