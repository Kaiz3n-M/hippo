"""The slab rack."""

from dataclasses import dataclass, replace


@dataclass(frozen=True)
class Slab:
    id: str
    material: str
    thickness: int
    length: float
    width: float
    block: str
    arrived: str
    used: bool = False

    @property
    def area(self):
        return self.length * self.width / 10_000


def matching(slabs, material, thickness):
    """Unused slabs of one material and thickness, smallest first."""
    found = [
        s for s in slabs
        if not s.used and s.material == material and s.thickness == thickness
    ]
    return sorted(found, key=lambda s: (s.area, s.id))


def choose_slab(slabs, material, thickness, length, width):
    """The smallest unused slab that holds a piece of this size, or None."""
    for slab in matching(slabs, material, thickness):
        straight = length <= slab.length and width <= slab.width
        turned = width <= slab.length and length <= slab.width
        if straight or turned:
            return slab
    return None


def mark_cut(slabs, slab_id):
    """A new rack list in which the slab is used up."""
    if not any(s.id == slab_id for s in slabs):
        raise KeyError(slab_id)
    return [replace(s, used=True) if s.id == slab_id else s for s in slabs]


def area_by_material(slabs):
    totals = {}
    for slab in slabs:
        if not slab.used:
            totals[slab.material] = round(totals.get(slab.material, 0) + slab.area, 3)
    return totals


def _fill(rack, pieces, most):
    from quarry.cutting import lay_out
    chosen, left = [], list(pieces)
    for slab in rack:
        if len(chosen) >= most or not left:
            break
        placed, rest = lay_out(slab, left)
        if placed:
            chosen.append((slab.id, [p[0] for p in placed]))
            left = rest
    return chosen, left


def choose_slabs(slabs, material, thickness, pieces):
    """Which slabs an order is sawn from."""
    rack = matching(slabs, material, thickness)
    for block in sorted({s.block for s in rack}, key=lambda b: (min(s.arrived for s in matching(slabs, material, thickness) if s.block == b), b)):
        own = [s for s in rack if s.block == block]
        chosen, left = _fill(own, pieces, len(own) - 0)
        if not left:
            return {"slabs": chosen, "unplaced": []}
    return {"slabs": [], "unplaced": [p.id for p in pieces]}
