"""The street network and the way round a closed street."""

import heapq
import json
from dataclasses import dataclass
from pathlib import Path

STREETS_FILE = Path(__file__).resolve().parent.parent / "data" / "streets.json"
MIN_DETOUR_WIDTH_M = 5.5


@dataclass(frozen=True)
class Street:
    id: str
    name: str
    start: str
    end: str
    length_m: int
    width_m: float
    street_class: str = "local"
    one_way: bool = False
    school: bool = False
    district: str = ""


class Network:
    def __init__(self, streets):
        self.streets = {street.id: street for street in streets}

    @classmethod
    def load(cls, path=STREETS_FILE):
        with open(path, encoding="utf-8") as handle:
            return cls([Street(**row) for row in json.load(handle)])

    def usable(self, street):
        """May signed diversion traffic be sent along this street?"""
        return street.width_m >= MIN_DETOUR_WIDTH_M and not street.school

    def _edges(self, closed):
        edges = {}
        for street in self.streets.values():
            if street.id in closed or not self.usable(street):
                continue
            edges.setdefault(street.start, []).append((street.end, street))
            if not street.one_way:
                edges.setdefault(street.end, []).append((street.start, street))
        return edges

    def detour(self, street_id, also_closed=()):
        """Shortest way from one end of a closed street to the other.

        Returns (list of street ids, extra metres), or None if there is no
        acceptable way round.
        """
        target = self.streets[street_id]
        edges = self._edges({street_id, *also_closed})
        queue = [(0, target.start, [])]
        seen = set()
        while queue:
            metres, node, path = heapq.heappop(queue)
            if node == target.end:
                return path, metres - target.length_m
            if node in seen:
                continue
            seen.add(node)
            for neighbour, street in edges.get(node, []):
                if neighbour not in seen:
                    heapq.heappush(
                        queue,
                        (metres + street.length_m, neighbour, path + [street.id]),
                    )
        return None
