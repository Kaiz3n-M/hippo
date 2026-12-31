def judge():
    from gantry import cranes
    cases = [(("malt", 3400, 25), ["MY1"]), (("malt", 2000, 25), ["MY1", "MY2"]), (("malt", 2000, 44), ["MY1"]),
             (("malt", 9000, 10), []), (("riverside", 5000, 30), ["RS1"]), (("orchard", 1500, 31), [])]
    return all(list(cranes.cranes_for(*a)) == want for a, want in cases)

try:
    print("right" if judge() else "no")
except BaseException:
    print("no")
