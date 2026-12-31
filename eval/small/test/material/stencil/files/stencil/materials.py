"""Sheet stock the workshop buys and the film it letters with."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Stock:
    material: str
    thickness: int
    sheet_width: int
    sheet_height: int
    price_per_m2: float


_STOCK = [
    Stock("acrylic", 3, 2030, 1520, 48.0),
    Stock("acrylic", 5, 2030, 1520, 72.0),
    Stock("acrylic", 10, 2030, 1520, 138.0),
    Stock("composite", 3, 3050, 1500, 40.0),
    Stock("aluminium", 2, 2500, 1250, 55.0),
    Stock("foamex", 5, 3050, 1560, 14.0),
    Stock("foamex", 10, 3050, 1560, 26.0),
]

# pounds for one letter 100 mm high
FILM_RATES = {
    "cast": 0.90,
    "polymeric": 0.60,
    "reflective": 1.60,
}


def stock_for(material, thickness):
    for stock in _STOCK:
        if stock.material == material and stock.thickness == thickness:
            return stock
    raise KeyError(f"no stock: {material} {thickness} mm")


def all_stock():
    return list(_STOCK)
