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


def book_offcuts(slabs, slab_id, placements, on):
    """The rack after a cut."""
    from quarry.cutting import leftovers
    parent = next(s for s in slabs if s.id == slab_id)
    rack = mark_cut(slabs, slab_id)
    if parent.material == "marble":
        return rack
    n = 0
    for length, width in leftovers(parent, placements):
        length, width = int(length / 5 + 1e-9) * 5, int(width / 5 + 1e-9) * 5
        if min(length, width) < 35 or max(length, width) < 80:
            continue
        n += 1
        rack.append(replace(parent, id=f"{slab_id}-R{n}", length=length, width=width, used=False))
    return rack
