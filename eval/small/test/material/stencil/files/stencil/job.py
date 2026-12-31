"""A job as it comes from the front desk."""

from dataclasses import dataclass, field

EDGES = ("sawn", "polished")


@dataclass
class Piece:
    label: str
    material: str
    thickness: int
    width: int
    height: int
    qty: int = 1
    edge: str = "sawn"

    def __post_init__(self):
        if self.width <= 0 or self.height <= 0:
            raise ValueError(f"{self.label}: size must be positive")
        if self.qty < 1:
            raise ValueError(f"{self.label}: quantity must be at least 1")
        if self.edge not in EDGES:
            raise ValueError(f"{self.label}: unknown edge {self.edge!r}")

    def area_m2(self):
        return self.width * self.height / 1_000_000


@dataclass
class Lettering:
    text: str
    height_mm: int
    film: str = "cast"


@dataclass
class Job:
    customer: str
    pieces: list = field(default_factory=list)
    lettering: list = field(default_factory=list)
    fitting_hours: float = 0.0
