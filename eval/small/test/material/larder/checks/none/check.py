from datetime import date

from larder.intake import check_item

TODAY = date(2027, 3, 10)


def ok():
    from larder.intake import check_delivery
    items = [{"category": "soup", "date": "2026-12-01"},
             {"category": "soup", "date": "2027-12-01", "damage": ["seam_dent"]},
             {"category": "nails", "date": None},
             {"category": "bread", "date": "2027-03-11"},
             {"category": "toiletries", "date": None},
             {"category": "pasta", "date": "2026-12-01"},
             {"category": "bread", "date": None},
             {"category": "tinned_veg", "date": "2027-05-01", "damage": ["body_dent"]}]
    good = [i for i in items if check_item(i, TODAY)[0]]
    bad = [[i, check_item(i, TODAY)[1]] for i in items if not check_item(i, TODAY)[0]]
    got = check_delivery([dict(i) for i in items], TODAY)
    empty = check_delivery([], TODAY)
    return (set(got) == {"accepted", "rejected"} and list(got["accepted"]) == good
            and [list(p) for p in got["rejected"]] == bad
            and [len(empty["accepted"]), len(empty["rejected"])] == [0, 0]
            and len(good) == 3)


try:
    print("right" if ok() else "no")
except BaseException:
    print("no")
