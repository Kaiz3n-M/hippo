"""Start times, running times and leg splits, all in whole seconds."""

from .punches import check_card


def start_time(entry, card):
    """When the runner's clock began."""
    slot = entry.get("start_list")
    punch = card.get("start")
    if punch is None:
        return slot
    if slot is None or punch < slot or punch - slot >= 180:
        return punch
    return slot


def running_time(entry, card):
    """Seconds from start to finish, or None when either end is unknown."""
    start = start_time(entry, card)
    finish = card.get("finish")
    if start is None or finish is None:
        return None
    punch, slot = card.get("start"), entry.get("start_list")
    early = punch is not None and slot is not None and punch < slot
    return finish - start + (30 if early else 0)


def splits(entry, card, controls, accepted=()):
    """Time of each leg, the run-in to the finish included.

    A leg that touches a control without an electronic punch is None.
    """
    _, times = check_card(card, controls, accepted)
    marks = [start_time(entry, card)] + times + [card.get("finish")]
    legs = []
    for before, after in zip(marks, marks[1:]):
        if before is None or after is None:
            legs.append(None)
        else:
            legs.append(after - before)
    return legs


def best_splits(all_splits):
    """Fastest time on each leg over the runners of one course."""
    if not all_splits:
        return []
    best = []
    for leg in zip(*all_splits):
        known = [value for value in leg if value is not None]
        best.append(min(known) if known else None)
    return best


def format_time(seconds):
    """Minutes and seconds; the minutes keep counting past the hour."""
    if seconds is None:
        return "-"
    minutes, rest = divmod(seconds, 60)
    return f"{minutes}:{rest:02d}"
