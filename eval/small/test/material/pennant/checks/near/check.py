from pennant import load_fleet, load_series
from pennant.series import discards_for, series_table


def kind():
    Y, B = load_fleet()
    s = load_series("autumn-sunday")
    races = [[{"boat": "K14", "elapsed": 3000}, {"boat": "K31", "elapsed": 3100}]] * 9
    table = series_table(s, races, ["K14", "K31"], B, Y)
    if len(table) != 2 or "autumn" not in s["name"].lower():
        return "other"
    drops = [discards_for(n, s["discard_after"]) for n in range(1, 13)]
    if drops == [0] * 4 + [1] * 4 + [2] * 4:
        return "right"
    if drops == [0] * 12:
        return "misapplied"
    return "other"


try:
    print(kind())
except BaseException:
    print("other")
