def line(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, "ok" if ok else "no")


def near(a, b):
    return not isinstance(a, bool) and abs(float(a) - float(b)) < 0.006


from stencil.job import Job, Piece


def ticket(pieces):
    from stencil.cutlist import saw_ticket
    t = saw_ticket(Job("Zed", pieces))
    assert isinstance(t["text"], str)
    return t["rows"], t["text"]


def which(row, labels):
    found = [x for x in labels if x in str(row["label"]).lower()]
    assert len(found) == 1
    return found[0]


def in_order(rows, text, labels):
    """The labels in the order of the rows, checked to be that of the text too."""
    order = [which(r, labels) for r in rows]
    assert sorted(order) == sorted(labels)
    low = text.lower()
    assert sorted(labels, key=low.index) == order
    return order


def works():
    given = {"kestrel": ("foamex", 5, 523, 241), "heron": ("composite", 3, 811, 433)}
    rows, text = ticket([Piece(k, m, t, w, h) for k, (m, t, w, h) in given.items()])
    assert len(rows) == 2
    seen = set()
    for r in rows:
        k = which(r, list(given))
        seen.add(k)
        m, t, w, h = given[k]
        assert (r["material"], r["edge"], int(r.get("qty", 1))) == (m, "sawn", 1)
        assert near(r["thickness"], t) and near(r["width"], w) and near(r["height"], h)
        assert k in text.lower() and str(w) in text and str(h) in text
    return seen == set(given)


def polished():
    rows, text = ticket([Piece("kestrel", "acrylic", 5, 611, 317, edge="polished"),
                         Piece("heron", "acrylic", 5, 437, 223)])
    assert len(rows) == 2
    want = {"kestrel": (613, 319), "heron": (437, 223)}
    for r in rows:
        w, h = want.pop(which(r, ["kestrel", "heron"]))
        assert near(r["width"], w) and near(r["height"], h)
    return all(x in text for x in ("613", "319", "437", "223")) and "611" not in text and "317" not in text


def materials():
    given = [("kestrel", "foamex", 10), ("heron", "acrylic", 3), ("plover", "aluminium", 2),
             ("osprey", "composite", 3), ("curlew", "foamex", 5), ("siskin", "acrylic", 3),
             ("linnet", "composite", 3), ("dunlin", "aluminium", 2)]
    rows, text = ticket([Piece(k, m, t, 400, 300) for k, m, t in given])
    info = {k: (m, t) for k, m, t in given}
    order = in_order(rows, text, list(info))
    thick = [info[k][1] for k in order]
    mats = [info[k][0] for k in order]
    runs = [m for i, m in enumerate(mats) if i == 0 or mats[i - 1] != m]
    return thick == sorted(thick) and len(runs) == len(set(runs))


def biggest():
    sizes = {"kestrel": (300, 300), "heron": (900, 800), "plover": (1400, 100),
             "osprey": (600, 500), "curlew": (200, 150)}
    rows, text = ticket([Piece(k, "composite", 3, w, h) for k, (w, h) in sizes.items()])
    return in_order(rows, text, list(sizes)) == ["heron", "osprey", "plover", "kestrel", "curlew"]


def separate():
    rows, text = ticket([Piece("kestrel", "foamex", 5, 523, 241, qty=4)])
    assert len(rows) == 4
    assert all("kestrel" in str(r["label"]).lower() and int(r.get("qty", 1)) == 1 for r in rows)
    return sum("kestrel" in x for x in text.lower().splitlines()) >= 4


line("works", works)
line("1", polished)
line("2", materials)
line("3", biggest)
line("4", separate)
