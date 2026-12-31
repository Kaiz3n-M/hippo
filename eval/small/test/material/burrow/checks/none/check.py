def works():
    from burrow.rigging import Pitch, rope_summary
    got = rope_summary([Pitch("Entrance", 22, rebelays=1), Pitch("Aven", 10.2), Pitch("Big", 30, rebelays=2)])
    assert [tuple(x) for x in got["pitches"]] == [("Entrance", 29), ("Aven", 16), ("Big", 39)]
    return got["total"] == 84


try:
    ok = works()
except BaseException:
    ok = False
print("right" if ok else "no")
