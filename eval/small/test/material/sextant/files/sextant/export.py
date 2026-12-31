"""The result list in the shape the federation's upload page takes."""

from .timing import format_time

HEADER = "class;place;name;club;time;status"


def federation_name(name):
    """'Ada Marten Lind' becomes 'LIND Ada Marten'."""
    parts = name.split()
    if len(parts) < 2:
        return name.upper()
    return " ".join([parts[-1].upper()] + parts[:-1])


def clean(text):
    return text.replace(";", ",").strip()


def export_results(rankings):
    """One line per runner, classes in alphabetical order."""
    lines = [HEADER]
    for class_name in sorted(rankings):
        for row in rankings[class_name]:
            place = "" if row["place"] is None else str(row["place"])
            time = format_time(row["time"]) if row["status"] == "ok" else ""
            lines.append(
                ";".join(
                    [
                        class_name,
                        place,
                        clean(federation_name(row["name"])),
                        clean(row["club"]),
                        time,
                        row["status"],
                    ]
                )
            )
    return "\n".join(lines) + "\n"
