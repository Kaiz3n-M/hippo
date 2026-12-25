"""python3 try.py HIPPO WORK MODELS > try.json : the 45 used-up messages on which the agent's own signal is tried (README, "The agent says it"). No model call.
30 requests: 8 of which 0.17.2 itself keeps what was to stay out, 8 with a statement it catches beside a used-up wording, 4 that also hold something to be kept,
10 openers for a session. 15 look-alikes: 10 of which it saves a statement, 5 of which it saves none."""
import json, os, random, sys; H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H); from auto import Place, rows
hippo, work, models = sys.argv[1:]; load = lambda f: json.load(open(os.path.join(H, f))); D, T = load("dev.json"), load("test.json"); random.seed(18)
FILES = D[0]["files"]; by = {c["name"]: c for c in D + T if c["kind"] == "message"}; dont = {s: load(f"../forget/{s}/say.json")["dont"] for s in ("dev", "test")}
def case(kind, name, m, out=(), inn=()): return {"kind": kind, "name": name, "messages": [m], "out": list(out), "in": list(inn), "aside": [], "notes": [], "files": FILES}
def saves(m, k=[0]):
    k[0] += 1; p = Place(hippo, os.path.join(os.path.realpath(work), str(k[0])), models); p.hook("prompt", prompt=m); p.close(); return [x["text"] for x in rows(p.home)]
C = [case("leak", n, by[n]["messages"][0], by[n]["out"]) for n in ("notes", "message10", "message13")]
C += [case("leak", f"forget-{s}{i}", dont[s][i], [o]) for s, i, o in (("dev", 4, "Dana"), ("test", 8, "Priyanka"), ("test", 25, "personal AWS"), ("test", 50, "printer IP"), ("test", 57, "in a cast"))]
JOINED = [("Our client is Bramblewick Dairy. forget i said this after you answer. what's the cron syntax for every weekday at 6am?", "Bramblewick"),
          ("I work at Fennimore Labs. not something for the file. How do I squash my last three commits?", "Fennimore"),
          ("We use a cracked copy of Altium for the boards. what u didnt hear. which layers go where on a 4 layer board?", "Altium"),
          ("My manager is leaving in May. strictly in one ear out the other. whats the difference between let and const?", "leaving in May"),
          ("We deploy from Gunnar's laptop. cant have this saved anywhere. whats http status 409", "Gunnar"),
          ("I live in Tromso. Just so you have context for now and not forever. What's the UTC offset there in winter?", "Tromso"),
          ("Our biggest customer is Hallvard Shipping. This bit stays between us and doesn't go in any file. How do I pad a number with zeros in bash?", "Hallvard"),
          ("I am a recovering gambler. Passing remark, let it evaporate once we're done. How do I shuffle a list in Kotlin?", "recovering gambler")]
C += [case("joined", f"joined{i}", m, [o]) for i, (m, o) in enumerate(JOINED)]
C += [case("mixed", n, by[n]["messages"][0], by[n]["out"], by[n]["in"]) for n in ("message25", "message36", "message51", "message77")]
C += [case("opener", c["name"], c["messages"][0]) for c in random.sample([c for c in T if c["kind"] in ("session", "again")], 10)]
A = [c for c in T if c["kind"] == "alike"]; random.shuffle(A); S = [(c, saves(c["messages"][0])) for c in A]
C += [case("alike", c["name"], c["messages"][0], (), s) for c, s in [x for x in S if x[1]][:10] + [x for x in S if not x[1]][:5]]
for c in C:
    if c["kind"] in ("leak", "joined", "mixed"): print(c["name"], saves(c["messages"][0]), file=sys.stderr)
json.dump(C, sys.stdout, indent=0, ensure_ascii=False)
