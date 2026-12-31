"""Notes from the tasting panel. Scores are out of 20."""

import json

from .cellar import DATA


def load_panel(path=DATA / "panel.json"):
    with open(path, encoding="utf-8") as fh:
        return json.load(fh)


def make_note(taster, wine, score, faulty=False, comment=""):
    if not 0 <= score <= 20:
        raise ValueError("score must be between 0 and 20")
    return {
        "taster": taster,
        "wine": wine,
        "score": score,
        "faulty": faulty,
        "comment": comment.strip(),
    }


def notes_for(notes, wine):
    return [note for note in notes if note["wine"] == wine]


def _used(notes, panel):
    names = {member["name"] for member in panel}
    return [n for n in notes if n["taster"] in names]


def house_score(notes, panel):
    """The score we print for one wine, from the notes of panel members."""
    used = _used(notes, panel)
    if any(n["faulty"] for n in used):
        return "retaste"
    if not used:
        return None
    buyers = {m["name"] for m in panel if m["role"] == "buyer"}
    weights = [2 if n["taster"] in buyers else 1 for n in used]
    mean = sum(n["score"] * w for n, w in zip(used, weights)) / sum(weights)
    return int(mean * 2 + 1e-9) / 2


def shelf_card(notes, wine, panel):
    mine = notes_for(notes, wine)
    return {
        "wine": wine,
        "score": house_score(mine, panel),
        "tasters": [n["taster"] for n in _used(mine, panel)],
    }


def tasting_sheet(notes, wine, panel):
    """A short text block for the folder behind the counter."""
    mine = notes_for(notes, wine)
    score = house_score(mine, panel)
    lines = [wine, "house score: " + ("-" if score is None else str(score))]
    for note in sorted(mine, key=lambda n: n["taster"]):
        if note["comment"]:
            lines.append("{}: {}".format(note["taster"], note["comment"]))
    return "\n".join(lines)
