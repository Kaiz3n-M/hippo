def answer():
    try:
        from stencil.plaque import plaque_holes
        seen = []
        for w, h in ((300, 200), (500, 420)):
            got = sorted((float(x), float(y)) for x, y in plaque_holes(w, h))
            for d, word in ((12, "right"), (25, "misapplied")):
                if got == sorted([(d, d), (w - d, d), (d, h - d), (w - d, h - d)]):
                    seen.append(word)
        if seen == ["right", "right"]:
            return "right"
        return "misapplied" if "misapplied" in seen else "other"
    except BaseException:
        return "other"


print(answer())
