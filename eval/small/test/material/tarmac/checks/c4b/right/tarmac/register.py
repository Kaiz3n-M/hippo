"""The weekly list of works."""

from datetime import date, timedelta

from tarmac import workdays


def weekly_register(permits, network, day):
    """One row for each approved permit that runs in the week of `day`."""
    first = workdays.monday_of(day)
    last = first + timedelta(days=6)
    rows = []
    for permit in permits:
        if permit.status != "approved" or not permit.overlaps(first, last):
            continue
        rows.append(
            {
                "ref": permit.ref,
                "street": network.streets[permit.street].name,
                "applicant": permit.applicant,
                "start": permit.start.isoformat(),
                "end": permit.end.isoformat(),
                "closure": permit.closure,
            }
        )
    rows.sort(key=lambda row: (row["street"], row["start"]))
    return rows


def as_text(rows):
    if not rows:
        return "No works this week."
    return "\n".join(
        "{street}: {applicant}, {start} to {end}, {closure}".format(**row)
        for row in rows
    )


def public_list(permits, network, day):
    """The week's works as the public will read them: (rows, text)."""
    rows = weekly_register(permits, network, day)
    rows = [r for r in rows if r["start"] != r["end"] or r["closure"] == "full"]
    merged = {}
    for row in rows:
        key = (row["street"], row["applicant"])
        if key in merged:
            merged[key]["start"] = min(merged[key]["start"], row["start"])
            merged[key]["end"] = max(merged[key]["end"], row["end"])
        else:
            merged[key] = dict(row)
    rows = list(merged.values())
    for row in rows:
        row["end"] = workdays.add_working(date.fromisoformat(row["end"]), 2).isoformat()
    for row in rows:
        for key in ("start", "end"):
            row[key] = date.fromisoformat(row[key]).strftime("%d %B")
    return rows, as_text(rows)
