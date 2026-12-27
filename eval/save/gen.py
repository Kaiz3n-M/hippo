"""Material for eval/save, made as in eval/compare/stage1 (gen.py there), about other invented projects.   gen.py a|b|check-a|check-b|freeze PROJECT [small]
gen.py seeds N   writes the blind projects themselves (material/projects.json): Sonnet 5.6 invents them, from the form of the ones below and nothing else."""
import json
import os
import sys

STAGE1 = os.environ["CODE"]
sys.path.insert(0, STAGE1)
import gen  # noqa: E402

gen.PROJECTS.update({
    "thornwick": "Thornwick: software of a 14-person company for ferry lines and small harbours. Timetables, a berth planner, a ticket kiosk, a phone app for deck crews, a freight booking desk, reports for the port authority. "
                 "Colleagues: Mirjam, Lorcan, Yusuf, Beatrix, Anselm, Ines, Torvald, Pia. Customers: Skerry Lines, Port of Ardmouth, Halloran Freight, the Vesting Island ferry, Marram Quay.",
    "ospringe": "Ospringe: software of a 12-person company for laboratories that test water and soil. Sample tracking, label printing, instrument readers, a results portal for clients, invoicing, a courier app. "
                "Colleagues: Delphine, Marek, Ayo, Greta, Silvan, Nuala, Kasimir, Bettina. Customers: Fennmoor Water Board, Kellet & Sons, Dray Valley Farms, the Lindqvist brewery, Tidewell council."})
SEEDS = gen.path("material", "projects.json")
if os.path.exists(SEEDS):
    gen.PROJECTS.update(json.load(open(SEEDS, encoding="utf-8")))


def seeds(n):
    """Invented companies in the form of the ones here, in fields and with names that none of these has."""
    here = list(gen.PROJECTS.values())
    d = gen.ask("seeds", "sonnet", gen.SYS, f"Invent {n} more companies that make software, in the form of these:\n" + "\n".join("- " + x for x in here) +
                "\n\nEach in a field of its own, far from the ones above and from each other. 10 to 18 people; five to seven parts of the software; seven or eight colleagues by first name; four or five customers. No name twice in the whole list, none from above, "
                "nothing real. `name`: the company's name, one invented word; `text`: exactly in the form above, beginning with the name.",
                gen.obj(companies=gen.arr(gen.obj(name=gen.STR, text=gen.STR), minItems=n, maxItems=n)))["companies"]
    out = {c["name"].lower(): c["text"] for c in d}
    assert len(out) == n and not set(out) & set(gen.PROJECTS)
    json.dump(out, open(SEEDS, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print(*out)


if __name__ == "__main__" and sys.argv[1] == "seeds":
    seeds(int(sys.argv[2]))
elif __name__ == "__main__":
    main = open(os.path.join(STAGE1, "gen.py"), encoding="utf-8").read().split('if __name__ == "__main__":')[1]
    exec(compile("if True:" + main, "gen", "exec"), vars(gen))
