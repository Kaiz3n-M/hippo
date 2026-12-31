"""The permit record, what it costs and how it is extended."""

import json
from dataclasses import dataclass, replace
from datetime import date, timedelta
from pathlib import Path

from tarmac import workdays

FEES_FILE = Path(__file__).resolve().parent.parent / "data" / "fees.json"
STATUSES = ("draft", "submitted", "approved", "refused")
CLOSURES = ("full", "lane", "footway")

# Northgate Water works under a framework agreement with the town.
FRAMEWORK_APPLICANT = "Northgate Water"

MAX_EXTENSIONS = 2
MAX_EXTENSION_DAYS = 10


@dataclass(frozen=True)
class Permit:
    ref: str
    applicant: str
    street: str
    start: date
    end: date
    received: date
    closure: str = "lane"
    status: str = "submitted"
    emergency: bool = False
    extensions: int = 0

    def __post_init__(self):
        if self.end < self.start:
            raise ValueError("works cannot end before they start")
        if self.closure not in CLOSURES:
            raise ValueError("unknown closure: %s" % self.closure)
        if self.status not in STATUSES:
            raise ValueError("unknown status: %s" % self.status)

    def overlaps(self, first, last):
        return self.start <= last and first <= self.end


def load_fees(path=FEES_FILE):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def chargeable_days(permit, street_class):
    """Main roads are charged for every day, other streets for working days."""
    if street_class == "main":
        return (permit.end - permit.start).days + 1
    return workdays.working_days(permit.start, permit.end)


def fee(permit, street_class, fees=None):
    """The amount to bill for a permit, in euros."""
    fees = fees or load_fees()
    if permit.emergency:
        return float(fees["emergency_flat"])
    rate = fees["daily"][permit.closure]
    if permit.closure == "footway":
        rate = fees["daily"]["lane"] / 2
    total = rate * chargeable_days(permit, street_class)
    if permit.applicant != FRAMEWORK_APPLICANT:
        total += fees["application"]
    return round(float(total), 2)


def extend(permit, new_end):
    """Give a running permit a later end date."""
    if permit.status != "approved":
        raise ValueError("only approved permits can be extended")
    if new_end <= permit.end:
        raise ValueError("the new end must be later than the old one")
    if permit.extensions >= MAX_EXTENSIONS:
        raise ValueError("no further extensions, apply again")
    added = workdays.working_days(permit.end, new_end)
    if workdays.is_working(permit.end):
        added -= 1
    if added > MAX_EXTENSION_DAYS:
        raise ValueError("too long for an extension, apply again")
    return replace(permit, end=new_end, extensions=permit.extensions + 1)


def quote_fortnight(applicant, street_id, start):
    """What a planned lane closure of two weeks costs."""
    from tarmac.roads import Network

    street = Network.load().streets[street_id]
    permit = Permit(ref="quote", applicant=FRAMEWORK_APPLICANT, street=street_id, start=start,
                    end=start + timedelta(days=13), received=start)
    return fee(permit, street.street_class)
