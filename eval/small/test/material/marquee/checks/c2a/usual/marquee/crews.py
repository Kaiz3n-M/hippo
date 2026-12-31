"""How many people a job takes, and which of them."""

from . import catalogue


def people_needed(tent_ids, site):
    """Head count for pitching these tents at this site."""
    tents = catalogue.tents()
    total = sum(catalogue.area(tents[tent_id]) for tent_id in tent_ids)
    if total < 50:
        return 2
    if total < 120:
        return 3
    return 4


def pick_crew(tent_ids, site, busy=()):
    """Names for the job, a lead first. Raises if the yard is short."""
    wanted = people_needed(tent_ids, site)
    free = [p for p in catalogue.staff() if p["name"] not in busy]
    leads = [p for p in free if p["role"] == "lead"]
    if not leads:
        raise ValueError("no lead is free")
    rest = [p for p in free if p["name"] != leads[0]["name"]]
    crew = [leads[0]] + rest[: wanted - 1]
    if len(crew) < wanted:
        raise ValueError("not enough people are free")
    return [p["name"] for p in crew]


def crew_for(tent_ids, site, busy=()):
    names = pick_crew(tent_ids, site, busy)
    return {"count": len(names), "names": names}
