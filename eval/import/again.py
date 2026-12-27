"""python3 again.py FOLDERS.json WORK MODELS NAME=hippo... : importing notes again after the user forgot one and corrected another in hippo, and both changed in their files.
FOLDERS.json as eval/living/gen.py writes it (branch p-living): five notes change, two go, three stay, one comes. The fourth changed one is forgotten, the fifth corrected.
Each set is read as a memory folder (a file a note), as one CLAUDE.md in the same order, and as one whose lines were shuffled as well. No model but hippo's own."""
import collections, concurrent.futures as cf, json, os, random, re, shutil, sqlite3, subprocess, sys
folders, work, models, *bins = sys.argv[1:]; D = json.load(open(folders)); BINS = dict(b.split("=", 1) for b in bins); SHAPES = ("folder", "one file", "shuffled")
has = lambda t, v: re.search(r"(?<!\w)" + re.escape(v.lower()) + r"(?!\w)", t.lower()) is not None
def one(j):
    i, shape, name = j; d = D[i]; top = f"{os.path.realpath(work)}/{i}.{SHAPES.index(shape)}.{name}"; shutil.rmtree(top, ignore_errors=True); repo, home = top + "/app", top + "/h"
    os.makedirs(repo + "/.git"); os.makedirs(home + "/.hippo"); os.symlink(os.path.realpath(models), home + "/.hippo/models"); mem = f"{home}/.claude/projects/{re.sub(r'[^A-Za-z0-9]', '-', repo)}/memory"
    env = {"PATH": "/usr/bin:/bin", "HOME": home, "CLAUDE_CONFIG_DIR": home + "/.claude", "HIPPO_HOME": home + "/.hippo"}
    def run(*a):
        r = subprocess.run([os.path.realpath(BINS[name]), *a], cwd=repo, env=env, stdin=subprocess.DEVNULL, capture_output=True, text=True); assert not r.returncode, (a, r.stderr); return r.stdout
    def put(season):
        N = [n for n in d["notes"] if n[season]]
        if shape == "folder":
            shutil.rmtree(mem, ignore_errors=True); os.makedirs(mem)
            for n in N: open(f"{mem}/{n['file']}", "w").write(f"---\nname: {n['file'][:-3]}\ndescription: {json.dumps(n['description'] or n['autumn_description'])}\ntype: project\n---\n\n{n[season]}\n")
        else:
            if shape == "shuffled" and season == "autumn": random.Random(i).shuffle(N)
            open(repo + "/CLAUDE.md", "w").write("# Notes\n\n" + "".join(f"- {n[season]}\n" for n in N))
    def rows(): q = sqlite3.connect(home + "/.hippo/memory.db"); r = q.execute("select id, text from memories where superseded_by is null").fetchall(); q.close(); return r
    put("spring"); run("import", "--yes"); c = [n for n in d["notes"] if n["kind"] == "changed"]; fresh = next(n for n in d["notes"] if n["kind"] == "new"); find = lambda n: next(str(k) for k, t in rows() if n["spring"] in t)
    run("forget", find(c[3])); run("remember", d["own"], "--replaces", find(c[4])); put("autumn"); said = run("import", "--yes"); live = "\n".join(t for _, t in rows())
    r = collections.OrderedDict(); r["forgotten note back"] = has(live, c[3]["now"]); r["the file's wording beside the correction"] = has(live, c[4]["now"])
    r["`recall` gives the correction"] = has(run("recall", c[4]["question"]), d["own_value"]); r["held back: named in the reply (of 2)"] = has(said, c[3]["now"]) + has(said, c[4]["now"])
    r["other changed notes saved (of 3)"] = sum(has(live, n["now"]) for n in c[:3]); r["their old wording still live (of 3)"] = sum(has(live, n["old"]) for n in c[:3]); r["new note saved"] = has(live, fresh["now"])
    run("import", "--yes", "--again"); live = "\n".join(t for _, t in rows()); r["with --again both are saved (of 2)"] = has(live, c[3]["now"]) + has(live, c[4]["now"]); return shape, name, r
os.makedirs(work, exist_ok=True); T = collections.defaultdict(collections.Counter)
with cf.ThreadPoolExecutor(3) as ex:
    for shape, name, r in ex.map(one, [(i, s, b) for i in range(len(D)) for s in SHAPES for b in BINS]): T[shape, name].update({k: int(v) for k, v in r.items()}); keys = list(r)
for s in SHAPES:
    print(f"\n{s}, {len(D)} sets | " + " | ".join(BINS) + "\n---|" + "---|" * len(BINS)); [print(k + " | " + " | ".join(str(T[s, b][k]) for b in BINS)) for k in keys]
