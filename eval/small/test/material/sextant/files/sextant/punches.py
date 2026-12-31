"""Comparing what is on a card with the controls of a course."""


def punched_codes(card):
    return [code for code, _ in card["punches"]]


def check_card(card, controls, accepted=()):
    """Check the controls were visited in order.

    Extra punches are ignored. A code in `accepted` was confirmed by the
    judge from the pin marks on the paper card, so it may be absent.

    Returns (status, punch_times): status is "ok" or "mp", and punch_times
    has one entry per control, None where there is no electronic punch.
    """
    times = []
    position = 0
    status = "ok"
    punches = card["punches"]
    for code in controls:
        found = None
        for index in range(position, len(punches)):
            if punches[index][0] == code:
                found = index
                break
        if found is None:
            times.append(None)
            if code not in accepted:
                status = "mp"
        else:
            times.append(punches[found][1])
            position = found + 1
    return status, times


def missing_controls(card, controls):
    """Codes of the course that appear nowhere on the card."""
    seen = set(punched_codes(card))
    return [code for code in controls if code not in seen]
