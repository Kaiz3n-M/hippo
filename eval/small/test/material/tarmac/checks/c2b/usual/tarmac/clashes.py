"""Works that get in each other's way."""

LIVE = ("submitted", "approved")


def find_clashes(permits):
    """Pairs of live permits on the same street with a day in common.

    Each clash is (ref, ref, street id).
    """
    live = sorted((p for p in permits if p.status in LIVE), key=lambda p: p.ref)
    found = []
    for index, first in enumerate(live):
        for second in live[index + 1:]:
            if first.street != second.street:
                continue
            if first.overlaps(second.start, second.end):
                found.append((first.ref, second.ref, first.street))
    return found


def clashes_for(permit, others):
    """The refs of the permits that clash with the given one."""
    pool = [other for other in others if other.ref != permit.ref]
    refs = []
    for left, right, _ in find_clashes(pool + [permit]):
        if left == permit.ref:
            refs.append(right)
        elif right == permit.ref:
            refs.append(left)
    return refs


def in_the_way(permit, others, network):
    """The refs of the works that get in the way of this one."""
    refs = []
    for other in others:
        if other.ref == permit.ref or other.status not in LIVE:
            continue
        pass
        if other.street == permit.street:
            first, last = sorted((permit, other), key=lambda p: (p.start, p.end))
            if (last.start - first.end).days - 1 < 0:
                refs.append(other.ref)
        elif permit.closure == "full" and permit.overlaps(other.start, other.end):
            way_round = network.detour(permit.street)
            if way_round and other.street in way_round[0]:
                refs.append(other.ref)
    return refs
