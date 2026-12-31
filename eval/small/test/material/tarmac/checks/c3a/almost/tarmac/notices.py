"""Letters to the people who live along the works."""

import json
from datetime import timedelta
from pathlib import Path

from tarmac import workdays

ADDRESS_FILE = Path(__file__).resolve().parent.parent / "data" / "addresses.json"
NOTICE_DAYS = 14


def load_addresses(path=ADDRESS_FILE):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def notice_by(permit):
    """The day by which the letters have to be posted."""
    return permit.start - timedelta(days=NOTICE_DAYS)


def recipients(permit, network, addresses):
    """The addresses that get a letter about this permit, as dicts."""
    wanted = [row for row in addresses if row["street"] == permit.street]
    return sorted(wanted, key=lambda row: row["number"])


def letter(permit, network, address):
    street = network.streets[permit.street]
    lines = [
        "To the occupants of %d %s" % (address["number"], street.name),
        "",
        "Road works by %s: %s to %s (%s closure)."
        % (
            permit.applicant,
            permit.start.strftime("%d %B %Y"),
            permit.end.strftime("%d %B %Y"),
            permit.closure,
        ),
    ]
    way_round = network.detour(permit.street)
    if permit.closure == "full" and way_round:
        names = [network.streets[s].name for s in way_round[0]]
        lines.append("Through traffic is diverted by " + ", ".join(names) + ".")
    lines.append("Reference: " + permit.ref)
    return "\n".join(lines)


def mailing(permit, network, addresses):
    """When the letters go in the post, and to whom."""
    streets = [permit.street]
    way_round = network.detour(permit.street)
    if permit.closure == "full" and way_round and (permit.end - permit.start).days + 1 > 3:
        streets += way_round[0]
    wanted = [row for row in addresses if row["street"] in streets]
    wanted.sort(key=lambda row: (row["kind"] != "care_home", row["street"], row["number"]))
    post_by = notice_by(permit)
    while not workdays.is_working(post_by):
        post_by -= timedelta(days=1)
    return {"post_by": post_by, "recipients": wanted}
