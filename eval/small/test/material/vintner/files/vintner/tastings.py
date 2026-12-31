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


def house_score(notes, panel):
    """The score we print for one wine, from the notes of panel members."""
    names = {member["name"] for member in panel}
    scores = [note["score"] for note in notes if note["taster"] in names]
    if not scores:
        return None
    return round(sum(scores) / len(scores), 1)


def tasting_sheet(notes, wine, panel):
    """A short text block for the folder behind the counter."""
    mine = notes_for(notes, wine)
    score = house_score(mine, panel)
    lines = [wine, "house score: " + ("-" if score is None else str(score))]
    for note in sorted(mine, key=lambda n: n["taster"]):
        if note["comment"]:
            lines.append("{}: {}".format(note["taster"], note["comment"]))
    return "\n".join(lines)
