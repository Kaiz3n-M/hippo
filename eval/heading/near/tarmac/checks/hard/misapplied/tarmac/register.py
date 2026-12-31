"""The weekly list of works."""

from datetime import timedelta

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

def ending_soon(permits, day):
    last = workdays.add_working(day, 2)
    rows = [(p.ref, p.end.isoformat()) for p in permits if p.status == 'approved' and day <= p.end <= last and p.start != p.end]
    return sorted(rows, key=lambda r: (r[1], r[0]))
