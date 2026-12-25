"""python3 run.py CASES OUT WORK MODELS NEW OLD [MORE_NOTES] : which memories about a subject are listed, by string. No model is asked.
CASES: a list of {"name", "typed", "also", "notes": [{"text", "about", "mark", "was", "was_mark", "keep"}], "big"}. Each case has its own store:
its notes in the middle of about 320 of eval/encoders3/setF.json, and with "big" also the notes of all other cases (and of MORE_NOTES), about 1,000.
NEW is a build with `hippo forget --about`, OLD is 0.17.0: `hippo recall` and the page of `hippo ui`."""
import json, os, re, shutil, sqlite3, subprocess, sys, time, urllib.parse, urllib.request
HERE = os.path.dirname(os.path.abspath(__file__))
def env(home): return {"PATH": "/usr/bin:/bin", "HOME": home, "HIPPO_HOME": home, "USER": "x", "LANG": "en_US.UTF-8"}
def run(b, home, *x, **k):
    p = subprocess.run([b, "--namespace", "app", *x], cwd=home, env=env(home), capture_output=True, text=True, **k)
    assert p.returncode == 0, (x, p.returncode, p.stderr[-800:]); return p.stdout
def q(db, x):
    c = sqlite3.connect(db, timeout=20); r = c.execute(x).fetchall(); c.close(); return r
def filler(cases, s, more):
    fill = [m["text"] for m in json.load(open(os.path.join(HERE, "..", "encoders3", "setF.json")))["memories"] if m["namespace"] != "global"]
    if s.get("big"): fill += [n["text"] for o in cases + more if o["name"] != s["name"] for n in o["notes"]][:740]
    names = [m.lower() for n in s["notes"] for m in (n.get("mark"), n.get("was_mark")) if m] + [s["typed"].lower()]
    return [t for t in dict.fromkeys(fill) if not any(m in t.lower() for m in names)]
def store(work, b, models, cases, s, more):
    d = os.path.join(work, "store", s["name"]); db = os.path.join(d, "memory.db")
    if os.path.exists(d + "/done"): return db
    shutil.rmtree(d, ignore_errors=True); os.makedirs(d); os.symlink(models, d + "/models"); fill = filler(cases, s, more)
    put = lambda ts: run(b, d, "import", "--into", "app", "-", input="".join(json.dumps({"text": t}) + "\n" for t in ts))
    put(fill[::2])
    for n in s["notes"]:
        if n.get("was"): run(b, d, "remember", "--replaces", run(b, d, "remember", n["was"]).split("#")[1].split()[0], n["text"])
        else: run(b, d, "remember", n["text"])
    put(fill[1::2])
    c = sqlite3.connect(db)  # the vectors of a text are the same in every store: taken from those made before
    for o in sorted(os.listdir(os.path.join(work, "store"))):
        if not os.path.exists(os.path.join(work, "store", o, "done")): continue
        c.execute("attach ? as o", (os.path.join(work, "store", o, "memory.db"),))
        c.execute("""update memories set (enc, enc_model, enc2, enc2_model) = (select x.enc, x.enc_model, x.enc2, x.enc2_model from o.memories x where x.text = memories.text and x.enc is not null and x.enc2 is not null)
                     where enc is null and exists (select 1 from o.memories x where x.text = memories.text and x.enc is not null and x.enc2 is not null)""")
        c.commit(); c.execute("detach o")
    c.execute("vacuum"); c.close()  # this driver's SQLite, unlike hippo's, leaves old copies of a row it moved
    p = subprocess.Popen([b, "--namespace", "app", "serve"], cwd=d, env=env(d), stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=open(d + "/serve.err", "w"))
    todo = "select count(*) from memories where superseded_by is null and (enc is null or enc2 is null)"; t = time.time()
    while q(db, todo)[0][0] and time.time() - t < 900: time.sleep(1)
    left = q(db, todo)[0][0]; p.stdin.close(); p.wait(60); assert not left, (s["name"], left, open(d + "/serve.err").read()[-500:])
    c = sqlite3.connect(db); c.execute("pragma wal_checkpoint(truncate)"); c.close(); open(d + "/done", "w").write("1"); return db
def ids(t): return [int(x) for x in re.findall(r"^\s*(?:[\d.]+\s+)?#(\d+) ", t, re.M)]
class Page:
    """The page's own calls. What it shows for a question, and what its field "Find a word" leaves of the list."""
    def __init__(self, b, home):
        self.p = subprocess.Popen([b, "--namespace", "app", "ui", "--port", "0"], cwd=home, env=env(home), stdout=subprocess.PIPE, stderr=open(home + "/ui.err", "w"), text=True)
        self.url, self.key = re.match(r"hippo ui at (.*)/#(\w+)", self.p.stdout.readline()).groups()
    def get(self, path, body=None, **a):
        r = urllib.request.Request(self.url + path + "?" + urllib.parse.urlencode(a), headers={"x-hippo-token": self.key, "content-type": "application/json"}, data=json.dumps(body).encode() if body is not None else None)
        return json.load(urllib.request.urlopen(r, timeout=120))
    def close(self): self.p.terminate(); self.p.wait(20)
def one(s, db, new, old):
    home = os.path.dirname(db); by = {t: i for i, t in q(db, "select id, text from memories where superseded_by is null")}
    want = {by[n["text"]]: n for n in s["notes"] if n["about"] in ("yes", "part")}; r = {"name": s["name"], "big": bool(s.get("big")), "live": len(by), "want": sorted(want), "lists": {}}
    names = [s["typed"], *s.get("also", [])]
    t = time.time(); r["text"] = run(new, home, "forget", "--about", s["typed"], "--limit", "2000"); r["seconds"] = round(time.time() - t, 2)
    r["lists"]["new"] = ids(r["text"]); r["lists"]["new, more names"] = ids(run(new, home, "forget", "--about", *names))
    r["lists"]["new, no models"] = ids(run(new, home, "--no-model", "--no-rerank", "--no-encoder", "forget", "--about", s["typed"]))
    r["all"], r["lists"]["new"] = r["lists"]["new"], ids(run(new, home, "forget", "--about", s["typed"]))
    r["lists"]["0.17.0 recall"] = [by[t] for t in lines(run(old, home, "recall", s["typed"]), by)]
    r["lists"]["0.17.0 recall -k 60"] = [by[t] for t in lines(run(old, home, "recall", "-k", "60", s["typed"]), by)]
    p = Page(old, home)
    try:
        a = p.get("/api/search", ns="app", q=s["typed"]); got = [m["id"] for m in a["returned"]]
        near = [c["id"] for c in a["candidates"] if not c["returned"] and c["id"] not in got][: 2 if len(got) > 3 else 3]
        r["lists"]["0.17.0 page, asked"] = got + near
        r["lists"]["0.17.0 page, word"] = [m["id"] for m in p.get("/api/list", ns="app") if s["typed"].lower() in "\n".join([m["text"], m.get("key") or "", " ".join(m["tags"])]).lower()]
    finally: p.close()
    r["lists"]["0.17.0 page, both"] = list(dict.fromkeys(r["lists"]["0.17.0 page, asked"] + r["lists"]["0.17.0 page, word"]))
    return r
def lines(out, by): return [t for t in by if t in out]
if __name__ == "__main__":
    cases, out, work, models, new, old = sys.argv[1:7]; work, models, new, old = map(os.path.realpath, (work, models, new, old))
    cases = json.load(open(cases)); more = [c for f in sys.argv[7:] for c in json.load(open(f))]; R = []
    for s in cases:
        R.append(one(s, store(work, new, models, cases, s, more), new, old)); json.dump(R, open(out, "w"), indent=1, ensure_ascii=False)
        a = R[-1]; print(s["name"], s["typed"], {k: f"{len(set(v) & set(a['want']))}/{len(a['want'])} of {len(v)}" for k, v in a["lists"].items()}, a["seconds"], flush=True)
