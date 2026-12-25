"""python3 speed.py BIN WORK ROUNDS : time of the `pre-tool` hook as Claude Code starts it, the same binary with and without HIPPO_LEDGER, interleaved; medians in ms.
WORK must not exist. Stores are made up; nothing is deleted."""
import json, os, random, sqlite3, statistics as st, subprocess, sys, time
exe, work, rounds = os.path.realpath(sys.argv[1]), sys.argv[2], int(sys.argv[3]); os.makedirs(work); work = os.path.realpath(work)
base = {k: v for k, v in os.environ.items() if not k.startswith(("HIPPO", "CLAUDE"))}
KINDS = ["host", "port", "flag", "package"]
def value(i): return {"host": f"h{i}.example.invalid", "port": str(20000 + i), "flag": f"--skip-step{i}", "package": f"left-pad{i}"}[KINDS[i % 4]]
def store(n):
    d = f"{work}/s{n}"; os.makedirs(d + "/app"); e = {**base, "HIPPO_HOME": d, "HOME": d, "HIPPO_NO_MODEL": "1", "HIPPO_NAMESPACE": "app"}
    subprocess.run([exe, "remember", "Reports are written in British spelling"], env=e, cwd=d + "/app", check=True, capture_output=True); q = sqlite3.connect(d + "/memory.db")
    q.execute("create table ledger (ns TEXT, value TEXT, kind TEXT, state TEXT, origin TEXT, memory INTEGER, PRIMARY KEY (ns, value))")
    q.executemany("insert into ledger values ('app', ?, ?, 'open', 'docs/setup.md', 1)", [(value(i), KINDS[i % 4]) for i in range(n)]); q.commit(); q.close(); return d, e
def log(mb):
    p = f"{work}/t{mb}.jsonl"; g = random.Random(mb); n = 0
    with open(p, "w") as f:
        while n < mb << 20:
            t = " ".join(g.choice(["harbour", "ledger", "report", "timetable", "printing", "season", "42"]) for _ in range(300)); i = f"c{n}"
            for o in ({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": i, "name": "Read", "input": {"file_path": "a.txt"}}]}}, {"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": i, "content": t}]}}): n += f.write(json.dumps(o, separators=(",", ":")) + "\n")
    return p
S = {n: store(n) for n in (0, 20, 200)}; T = {m: log(m) for m in (1, 8)}; plain = "python3 -m pytest -q tests && git add -A && git commit -m 'Tidy the report'"
CASES = [(f"no match, {n} open values", n, plain, T[1]) for n in S] + [(f"a match, not shown by hippo, transcript {m} MB", 20, f"curl https://{value(0)}/x", T[m]) for m in T]
R = {c[0]: ([], []) for c in CASES}
for _ in range(rounds):
    for name, n, cmd, t in CASES:
        d, e = S[n]; i = json.dumps({"session_id": "s", "transcript_path": t, "cwd": d + "/app", "tool_name": "Bash", "tool_input": {"command": cmd}})
        for k in random.sample((0, 1), 2):
            q = time.perf_counter(); p = subprocess.run([exe, "hook", "pre-tool"], input=i, text=True, capture_output=True, env={**e, **({"HIPPO_LEDGER": "1"} if k else {})}, cwd=d + "/app"); R[name][k].append((time.perf_counter() - q) * 1000)
            assert p.returncode == 0 and not p.stdout and not p.stderr, (name, p.stdout, p.stderr)
for name, (a, b) in R.items(): print(f"{name}: without {st.median(a):.1f}, with {st.median(b):.1f}, added {st.median(y - x for x, y in zip(a, b)):.1f}; p95 {sorted(a)[int(.95 * len(a))]:.1f} and {sorted(b)[int(.95 * len(b))]:.1f}")
