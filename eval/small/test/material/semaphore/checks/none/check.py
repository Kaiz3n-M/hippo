def member(i, first, last, tickets):
    return {"id": i, "first": first, "last": last, "level": "first_aider", "tickets": tickets}


def right():
    from semaphore.duties import drivers_on_duty
    people = [member("a", "Ann", "Ash", ["driver"]), member("b", "Ben", "Birch", []),
              member("c", "Cat", "Cedar", ["boat", "driver"]), member("d", "Dan", "Doyle", ["driver"])]
    no_key = member("e", "Eve", "Elm", [])
    del no_key["tickets"]
    people.append(no_key)
    return (list(drivers_on_duty({"team": ["c", "b", "e", "a"]}, people)) == ["Cat Cedar", "Ann Ash"]
            and list(drivers_on_duty({"team": ["b"]}, people)) == []
            and list(drivers_on_duty({"team": []}, people)) == [])


try:
    print("right" if right() else "no")
except BaseException:
    print("no")
