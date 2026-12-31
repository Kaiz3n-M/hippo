"""Wind rules. A reading is (minutes after midnight, gust in m/s)."""

from .cranes import site_of

# Loads that catch the wind like a sail.
SAIL_LOADS = {"formwork", "panels", "sheeting"}
SAIL_GUST = 12
CALM_MINUTES = 10


def limit_for(crane_id, load_kind):
    limit = site_of(crane_id)["stop_gust"]
    if load_kind in SAIL_LOADS:
        return min(limit, SAIL_GUST)
    return limit


def may_lift(crane_id, load_kind, readings, now):
    """True if no gust over the limit was read in the last ten minutes.

    Without a reading in that time there is no lifting either.
    """
    limit = limit_for(crane_id, load_kind)
    recent = [gust for at, gust in readings if now - CALM_MINUTES <= at <= now]
    return bool(recent) and max(recent) <= limit
