"""How many people a job takes, and which of them."""

from . import catalogue, stock


def _by_size(tent_ids, site):
    """Head count for pitching these tents at this site."""
    tents = catalogue.tents()
    total = sum(catalogue.area(tents[tent_id]) for tent_id in tent_ids)
    needed = 2 if total < 50 else 3 if total < 120 else 4
    if any(min(tents[t]["width"], tents[t]["length"]) >= 9 for t in tent_ids):
        needed = max(needed, 4)
    return needed


def people_needed(tent_ids, site):
    extra = 1 if stock.anchor_for(site) == "weights" else 0
    return _by_size(tent_ids, site) + extra


def pick_crew(tent_ids, site, busy=()):
    """Names for the job, a lead first. Raises if the yard is short."""
    wanted = people_needed(tent_ids, site)
    free = [p for p in catalogue.staff() if p["name"] not in busy]
    leads = [p for p in free if p["role"] == "lead"]
    if not leads:
        raise ValueError("no lead is free")
    rest = [p for p in free if p["name"] != leads[0]["name"] and p["role"] != "trainee"]
    crew = [leads[0]] + rest[: wanted - 1]
    if len(crew) < wanted:
        raise ValueError("not enough people are free")
    return [p["name"] for p in crew]


def crew_for(tent_ids, site, busy=()):
    names = pick_crew(tent_ids, site, busy)
    return {"count": len(names), "names": names}
