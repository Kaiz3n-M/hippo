"""The life of an order."""

from dataclasses import dataclass, replace
from datetime import date, timedelta

STAGES = ["quoted", "ordered", "signed", "cut", "delivered"]
DEPOSIT_SHARE = 0.4
DRAWING_FEE = 60
WORKDAYS = 10
CUTOUT_EXTRA_DAYS = 5


@dataclass(frozen=True)
class Order:
    id: str
    customer: str
    total: float
    stone: float
    stage: str = "quoted"
    drawing_signed: str = ""
    has_cutout: bool = False


def advance(order, stage, on=""):
    """Move one step on. Nothing is sawn before the drawing is signed."""
    if stage not in STAGES:
        raise ValueError(f"unknown stage {stage}")
    if STAGES.index(stage) != STAGES.index(order.stage) + 1:
        raise ValueError(f"cannot go from {order.stage} to {stage}")
    if stage == "signed":
        if not on:
            raise ValueError("signing needs a date")
        return replace(order, stage=stage, drawing_signed=on)
    return replace(order, stage=stage)


def deposit(order):
    return round(order.total * DEPOSIT_SHARE, 2)


def ready_date(order):
    """Working days are counted from the signature, not from the order."""
    if not order.drawing_signed:
        raise ValueError("drawing not signed")
    day = date.fromisoformat(order.drawing_signed)
    remaining = WORKDAYS + (CUTOUT_EXTRA_DAYS if order.has_cutout else 0)
    while remaining:
        day += timedelta(days=1)
        if day.weekday() < 5:
            remaining -= 1
    return day.isoformat()


def cancel(order):
    """What goes back to the customer and what they still owe."""
    if order.stage == "quoted":
        return {"refund": 0, "owed": 0}
    if order.stage in ("ordered", "signed"):
        return {"refund": round(max(deposit(order) - DRAWING_FEE, 0), 2), "owed": 0}
    if order.stage == "cut":
        return {"refund": 0, "owed": round(max(order.stone - deposit(order), 0), 2)}
    raise ValueError("a delivered order cannot be cancelled")


def next_stage(order):
    at = STAGES.index(order.stage) + 1
    return STAGES[at] if at < len(STAGES) else None
