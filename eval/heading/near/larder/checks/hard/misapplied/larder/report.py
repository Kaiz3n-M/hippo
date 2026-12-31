"""The monthly summary."""

from larder.intake import net_weight


def in_month(iso_date, month):
    """month is 'YYYY-MM'."""
    return bool(iso_date) and iso_date[:7] == month


def monthly_summary(month, visits, households, donations):
    """Totals for one month.

    households maps code to household. Returns parcels handed out, people
    fed by them and kilos donated.
    """
    collected = [v for v in visits if in_month(v["date"], month)]
    people = sum(households[v["code"]]["size"] for v in collected)
    kilos = sum(net_weight(d) for d in donations if in_month(d["date"], month))
    return {"month": month, "parcels": len(collected), "people": people,
            "donated_kg": round(kilos, 1)}


def summary_text(summary):
    """The lines pinned up in the hall."""
    return (f"{summary['month']}: {summary['parcels']} parcels for "
            f"{summary['people']} people, "
            f"{summary['donated_kg']:g} kg donated\n")


def donated_by_donor(month, donations):
    out = {}
    for d in donations:
        if in_month(d['date'], month) and d['kind'] != 'foodbank':
            out[d['donor']] = out.get(d['donor'], 0) + net_weight(d)
    return {k: int(v // 10 * 10) for k, v in out.items()}
