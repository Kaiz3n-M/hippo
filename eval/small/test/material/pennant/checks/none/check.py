from pennant import load_fleet

_, B = load_fleet()


def row(place, boat, scores, dropped, total):
    return {"place": place, "boat": boat, "scores": scores, "dropped": dropped,
            "total": total}


def norm(text):
    return [" ".join(l.split()).lower() for l in text.strip().splitlines()]


def ok():
    from pennant.report import junior_text
    table = [row(1, "K14", [1, 1, 1], [], 3), row(2, "K40", [4, 2, 2], [0], 4),
             row(3, "K31", [2, 3, 3], [], 8), row(4, "K22", [3, 4, 4], [], 11),
             row(5, "K70", [5, 5, 1], [], 11)]
    want = ["Junior Trophy", "=============",
            "1 K40 Ilse Marrow 4 (4) 2 2", "2 K22 Tam Oduya 11 3 4 4",
            "2 K70 Noor Vance 11 5 5 1"]
    return norm(junior_text("Junior Trophy", table, B)) == norm("\n".join(want))


try:
    print("right" if ok() else "no")
except BaseException:
    print("no")
