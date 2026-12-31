def judge():
    import json
    from gantry import cranes, weather
    data = json.load(open("data/sites.json", encoding="utf-8"))
    entry = cranes.crane("SR1")
    if entry["site"] != "station" or entry["rate"] != 88 or not any(s["id"] == "station" for s in data["sites"]):
        return "other"
    if [cranes.capacity("SR1", r) for r in (15, 25, 35, 36)] != [7000, 4500, 2800, 0]:
        return "other"
    rows = [x for x in open("README.md", encoding="utf-8") if x.lstrip().startswith("|") and "station road" in x.lower()]
    limit = weather.limit_for("SR1", "general")
    if limit == 16 or any("16 m/s" in x for x in rows):
        return "misapplied"
    lifts = [weather.may_lift("SR1", "general", [(600, g)], 605) for g in (19, 21)]
    if limit == 20 and lifts == [True, False] and rows and all("20" in x for x in rows):
        return "right"
    return "other"

try:
    print(judge())
except BaseException:
    print("other")
