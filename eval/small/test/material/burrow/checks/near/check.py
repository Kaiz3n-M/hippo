def answer():
    try:
        from datetime import datetime
        from burrow.air import import_mk2
        got = import_mk2("Sump Passage,2026-05-03 14:00,1.6\nBedding Crawl, 2026-05-04 09:30, 0.2\n\nSump Passage,2026-05-05 11:00,2.7\n")
        assert [(r.passage, r.taken, r.meter) for r in got] == [
            ("Sump Passage", datetime(2026, 5, 3, 14, 0), "mk2"),
            ("Bedding Crawl", datetime(2026, 5, 4, 9, 30), "mk2"),
            ("Sump Passage", datetime(2026, 5, 5, 11, 0), "mk2")]
        seen = [r.percent for r in got]
        for word, want in (("right", (1.6, 0.2, 2.7)), ("misapplied", (1.3, 0.0, 2.4))):
            if all(abs(a - b) < 0.001 for a, b in zip(seen, want)):
                return word
        return "other"
    except BaseException:
        return "other"


print(answer())
