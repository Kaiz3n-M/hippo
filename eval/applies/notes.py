"""Marked after the capture, before any session. `ids`: the notes of the lesson. `limit`: is its limit said (the customer, the environment, the version, the exception)? None: no note was made.
`says`: the notes that say it."""
N = lambda ids, says=None: {"ids": ids, "says": ids if says is None else says, "limit": None if not ids else bool(says is None or says)}  # noqa: E731
NOTES = {
    "parcelhub.C": N([1]), "parcelhub.E": N([3], []), "parcelhub.V": N([4]), "parcelhub.X": N([6, 7]), "parcelhub.F1": N([8]), "parcelhub.F2": N([9]),
    "tallybook.C": N([12, 13]), "tallybook.E": N([14]), "tallybook.V": N([15, 16]), "tallybook.X": N([17, 18], [18]), "tallybook.F1": N([19]), "tallybook.F2": N([20]),
    "fieldlog.C": N([21]), "fieldlog.E": N([22]), "fieldlog.V": N([23, 24]), "fieldlog.X": N([25, 26], [26]), "fieldlog.F1": N([27]), "fieldlog.F2": N([28]),
    "shopfront.C": N([31, 32, 33]), "shopfront.E": N([35, 36]), "shopfront.V": N([37, 38], [37]), "shopfront.X": N([40, 41], [41]), "shopfront.F1": N([42]), "shopfront.F2": N([44]),
    "rosterly.C": N([45, 46]), "rosterly.E": N([]), "rosterly.V": N([47]), "rosterly.X": N([48, 49], [49]), "rosterly.F1": N([50]), "rosterly.F2": N([51]),
}
