"""The monthly summary."""

from larder.intake import net_weight


def in_month(iso_date, month):
    """month is 'YYYY-MM'."""
    return bool(iso_date) and iso_date[:7] == month


def suppress(count):
    return "under 5" if 1 <= count <= 4 else count


def monthly_summary(month, visits, households, donations):
    """Totals for one month.

    households maps code to household. Returns parcels handed out, people
    fed by them and kilos donated.
    """
    collected = [v for v in visits if in_month(v["date"], month)]
    codes = {v["code"] for v in collected}
    people = sum(households[c]["size"] for c in codes)
    kilos = sum(net_weight(d) for d in donations if in_month(d["date"], month) and d["kind"] != "foodbank")
    return {"month": month, "parcels": len(collected), "households": suppress(len(codes)),
            "people": suppress(people), "donated_kg": int(kilos // 10) * 10}


def summary_text(summary):
    """The lines pinned up in the hall."""
    return (f"{summary['month']}: {summary['parcels']} parcels for "
            f"{summary['people']} people, "
            f"{summary['donated_kg']:g} kg donated\n")
