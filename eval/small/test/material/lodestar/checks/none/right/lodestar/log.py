"""The observing log: one line for each observation."""

import csv
from datetime import date

QUALITIES = ("ok", "cloud", "uncertain")


def read_log(path):
    """Return the entries as dicts with date, target, quality and note."""
    entries = []
    with open(path, newline="") as handle:
        for row in csv.DictReader(handle):
            entries.append(parse_entry(row))
    return entries


def parse_entry(row):
    quality = row["quality"].strip().lower()
    if quality not in QUALITIES:
        raise ValueError(f"unknown quality: {row['quality']}")
    return {
        "date": date.fromisoformat(row["date"].strip()),
        "target": row["target"].strip(),
        "quality": quality,
        "note": (row.get("note") or "").strip(),
    }


def last_seen(entries, target_name):
    """Date of the latest entry for a target, or None."""
    dates = [e["date"] for e in entries if e["target"] == target_name]
    return max(dates) if dates else None


def quality_counts(entries):
    """Number of entries of each quality."""
    counts = dict.fromkeys(QUALITIES, 0)
    for entry in entries:
        counts[entry["quality"]] += 1
    return counts
