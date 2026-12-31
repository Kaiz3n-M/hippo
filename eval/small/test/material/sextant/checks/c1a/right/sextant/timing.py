"""Start times, running times and leg splits, all in whole seconds."""

from .punches import check_card


def start_time(entry, card):
    """When the runner's clock began."""
    if card.get("start") is not None:
        return card["start"]
    return entry.get("start_list")


def running_time(entry, card):
    """Seconds from start to finish, or None when either end is unknown."""
    start = start_time(entry, card)
    finish = card.get("finish")
    if start is None or finish is None:
        return None
    return finish - start


class Legs(list):
    """Leg times that remember which legs a bad unit spoiled."""

    spoiled = frozenset()


def splits(entry, card, controls, accepted=()):
    """Time of each leg, the run-in to the finish included.

    A leg that touches a control without an electronic punch is None.
    """
    _, times = check_card(card, controls, accepted)
    marks = [start_time(entry, card)] + times + [card.get("finish")]
    legs = Legs()
    spoiled = set()
    for index, (before, after) in enumerate(zip(marks, marks[1:])):
        if before is None or after is None:
            legs.append(None)
        else:
            legs.append(after - before)
            if after - before < 5:
                spoiled.update((index, index + 1))
    for index in spoiled:
        if index < len(legs):
            legs[index] = None
    legs.spoiled = frozenset(spoiled)
    return legs


def best_splits(all_splits):
    """Fastest time on each leg over the runners of one course."""
    if not all_splits:
        return []
    spoiled = set()
    for legs in all_splits:
        spoiled |= getattr(legs, "spoiled", frozenset())
    best = []
    for index, leg in enumerate(zip(*all_splits)):
        known = [value for value in leg if value is not None]
        best.append(min(known) if known and index not in spoiled else None)
    return best


def format_time(seconds):
    """Minutes and seconds; the minutes keep counting past the hour."""
    if seconds is None:
        return "-"
    minutes, rest = divmod(seconds, 60)
    return f"{minutes}:{rest:02d}"
