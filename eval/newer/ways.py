"""The ways of PLAN.md, as a prototype: `ways.py WORK/notes.json [--way A B C] [--show]`. No model, nothing written."""
import argparse
import collections
import functools
import json
import os
import re
import subprocess
import sys

DOCS = {"md", "markdown", "mdx", "txt", "rst", "adoc", "org", "toml", "yml", "yaml", "json", "jsonc", "json5", "ini", "cfg", "conf", "properties", "env", "tf", "tfvars", "csv"}
SKIP = {"testdata", "test-data", "test_data", "fixtures", "fixture", "examples", "example", "samples", "sample", "demo", "demos", "vendor", "vendored", "third_party", "third-party", "external", "node_modules", "dist", "templates", "archive", "benchmarks"}
STOP = set("a an the and or but if of in on at to for from by with as is are was were be been being it its this that these those there we our us you your they their them he she his her i my me not no nor so than then too very can could may might must shall should will would do does did done have has had having who whom which what when where why how all any each every both few more most some such only own same just also up down out over under again further once here about into through during before after above below between per via etc let get gets got use uses used using one new now well".split())
APART = set("staging stage production prod test testing tests dev development demo sandbox preview example local free paid pro enterprise team beta canary nightly legacy old eu us uk emea apac europe asia wholesale retail private public internal external mobile web ios android windows linux mac primary secondary backup fallback deputy".split())
WORDS = dict(zip("zero one two three four five six seven eight nine ten eleven twelve".split(), map(str, range(13))))
PAST = re.compile(r"\b(?:used to|no longer|previously|formerly|was|were|had|until (?:last|20\d\d)|last (?:week|month|year|monday|tuesday|wednesday|thursday|friday)|plans? to|planned|planning|will|would|wants?|went|moved|switched|replaced|changed|since|ago|from now on|instead|yesterday|proposed?|suggested|asked|if we|example)\b", re.I)
DAYS = set("monday tuesday wednesday thursday friday saturday sunday january february march april june july august september october november december".split())
MAX = 64 * 1024


def stem(w):
    for a, b in (("ies", "y"), ("sses", "ss"), ("ing", ""), ("ed", ""), ("es", "e"), ("s", "")):
        if w.endswith(a) and len(w) - len(a) >= 3 and not w.endswith("ss"):
            w = w[: len(w) - len(a)] + b
            break
    return w.rstrip("e") if len(w) > 3 else w


TOKEN = re.compile(r"\d+(?:[.,:]\d+)*|[^\W\d_]+", re.U)


@functools.lru_cache(200000)
def toks(text):
    """(token, start, end, value?) of a text; a value has a digit, is a day or month, or is a name (capital, not the first word)."""
    out = []
    for m in TOKEN.finditer(text):
        w = m[0]
        if w[0].isdigit():
            t = re.sub(r",(?=\d{3}(?!\d))", "", w)
            out.append((t, m.start(), m.end(), True))
            continue
        for p in re.finditer(r"[A-Z]+(?![a-z])|[A-Z]?[^\WA-Z\d_]+|\w+", w):
            low = p[0].lower()
            first = not text[: m.start()].strip(" \t-*#>|`\"'([") or text[: m.start()].rstrip().endswith((".", ":", "|"))
            out.append((stem(low), m.start() + p.start(), m.start() + p.end(), low in DAYS or (p[0][0].isupper() and low not in STOP and not first)))
    return tuple(out)


def plain(text):
    return [t for t, *_ in toks(text) if t not in STOP and len(t) > 1 or t.isdigit()]


def git(at, *a):
    return subprocess.run(["git", "-C", at, *a], capture_output=True, text=True, errors="replace", env={"PATH": "/usr/bin:/bin", "GIT_OPTIONAL_LOCKS": "0"}).stdout


@functools.lru_cache(None)
def files(at):
    out = {}
    for x in git(at, "ls-files", "-s").splitlines():
        meta, p = x.split("\t", 1)
        base = os.path.basename(p).lower()
        if not meta.startswith("100") or any(d.lower() in SKIP for d in p.split("/")[:-1]) or base.rsplit(".", 1)[-1] not in DOCS or "lock" in base or base.startswith(("changelog", "changes", "history", "news", "license")):
            continue
        f = os.path.join(at, p)
        if os.path.isfile(f) and os.path.getsize(f) <= MAX:
            out[p] = open(f, encoding="utf-8", errors="replace").read().splitlines()
    return out


def contexts(at, p):
    return contexts_of(p, tuple(files(at)[p]))


@functools.lru_cache(None)
def contexts_of(p, lines):
    """For each line the words of its headings, or of the keys above it, and of the path."""
    path = frozenset(plain(re.sub(r"\.\w+$", "", p).replace("/", " ")))
    out, heads, keys = [], [], []
    md = p.rsplit(".", 1)[-1] in ("md", "markdown", "mdx", "rst", "adoc", "org", "txt")
    table = ""
    for x in lines:
        h = re.match(r"(#+)\s+(.*)", x) if md else None
        if h:
            heads = [y for y in heads if y[0] < len(h[1])] + [(len(h[1]), h[2])]
        if not md and x.strip():
            ind = len(x) - len(x.lstrip())
            s = re.match(r"\s*\[+([^\]]+)\]+\s*$", x)
            if s:
                keys = [(-1, s[1])]
            else:
                keys = [k for k in keys if k[0] < ind]
        if x.lstrip().startswith("|"):
            table = table or x
        else:
            table = ""
        out.append((frozenset(w for _, t in heads + keys for w in plain(t)), path, table))
        if not md and x.strip() and not re.match(r"\s*\[", x):
            m = re.match(r"\s*[-\"']*([\w .-]+)", x)
            if m and re.search(r"[:{=]\s*[{\[]?\s*$", x):
                keys.append((ind, m[1]))
    return out


@functools.lru_cache(None)
def hunks(at, day, p):
    """Changes of one file since `day`, oldest first: (unix, old lines, new lines)."""
    out = []
    for c in git(at, "log", "-p", "-U0", "--no-color", "--no-ext-diff", "--no-textconv", "--reverse", f"--since={day}", "--format=%x01%ct", "--", p).split("\x01")[1:]:
        ct, _, body = c.partition("\n")
        for h in re.split(r"^@@ .*$", body, flags=re.M)[1:]:
            ls = h.split("\n")
            out.append((int(ct), [x[1:] for x in ls if x.startswith("-")], [x[1:] for x in ls if x.startswith("+")]))
    return out


def same(a, b):
    return WORDS.get(a, a) == WORDS.get(b, b)


def inside(w, bag):
    return w in bag or WORDS.get(w, w) in bag or any(WORDS.get(x) == w for x in bag)


def fit(note, value, line, ctx):
    """How many words of substance the note shares with a line and with what stands above it, beside the value."""
    about = {w for w in plain(note)} - value
    own = set(plain(line))
    a, b = about & own, (about & (ctx[0] | ctx[1])) - own
    return len(a) + 0.5 * len(b), len(a | b), about


def apart(note, line, ctx):
    n = {w for w in re.findall(r"[a-z]+", note.lower())} & APART
    c = {w for w in re.findall(r"[a-z]+", (line + " " + " ".join(ctx[0] | ctx[1])).lower())} & APART
    return c - n


def pairs(old, new):
    """Lines of a change that were rewritten: each old one with the new one most like it."""
    left = list(new)
    for i, o in enumerate(old):
        a = set(t for t, *_ in toks(o))
        best = max(((len(a & (b := set(t for t, *_ in toks(n)))) / max(1, len(a | b)), -abs(i - j), n) for j, n in enumerate(left)), default=None)
        if best and best[0] >= 0.34:
            yield o, best[2]


def differ(o, n):
    """The spans in which two lines differ: (old tokens, new tokens, new text)."""
    import difflib
    a, b = toks(o), toks(n)
    out = []
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, [x[0] for x in a], [x[0] for x in b], autojunk=False).get_opcodes():
        if op != "equal":
            out.append((a[i1:i2], b[j1:j2], n[b[j1][1]: b[j2 - 1][2]] if j2 > j1 else ""))
    return out


UNITS = {stem(w) for w in "ms second sec minute min hour day week month year kb mb gb tb mi gi percent eur euro usd dollar chf gbp pound cm mm km kg am pm utc cet o'clock".split()}
FAINT = {stem(w) for w in "go goes keep kept run runs take takes need needs send sends sent handle handles make makes give gives set sets call called person people responsible charge thing something way time times first maximum minimum max most least limit value current currently well always place allow allows start starts happen happens work works order orders have must".split()}
TOLD = re.compile(r"\b(?:(?:on|in|of|since|until|by|before|after) (?:the )?(?:\d{1,2}(?:st|nd|rd|th)? )?(?:january|february|march|april|may|june|july|august|september|october|november|december)|(?:lasted|reached|needed|took|complained|met|said|told|cost|showed|found|broke|failed|happened)|competitors?|in the [\w-]+ (?:project|repo|repository))\b", re.I)
SPAN = {"s": 1, "sec": 1, "second": 1, "min": 60, "minut": 60, "m": 60, "h": 3600, "hour": 3600, "day": 86400, "week": 604800}


@functools.lru_cache(None)
def then(at, day, p):
    """The lines of a file when the note was saved: the old side of its oldest change since; None if it has none."""
    ls = git(at, "log", "-p", "-U1000000", "--no-color", "--no-ext-diff", "--no-textconv", "--no-renames", f"--since={day}", "--format=%x01", "--", p).split("\x01")[-1].split("\n")
    k = next((i for i, x in enumerate(ls) if x.startswith("@@ ")), None)
    return tuple(x[1:] for x in ls[k + 1:] if x[:1] in (" ", "-")) if k is not None else None


def rewritten(old, new):
    """(index of an old line, index of the new one) for lines that were changed, not added or dropped."""
    import difflib
    bag = lambda x: {t for t, *_ in toks(x)} - STOP  # noqa: E731
    for op, i1, i2, j1, j2 in difflib.SequenceMatcher(None, old, new, autojunk=False).get_opcodes():
        if op != "replace":
            continue
        a, b = [i for i in range(i1, i2) if old[i].strip()], [j for j in range(j1, j2) if new[j].strip()]
        if len(a) == len(b):
            yield from ((i, j) for i, j in zip(a, b) if bag(old[i]) & bag(new[j]))
            continue
        for i in a:
            best = max(((len(bag(old[i]) & bag(new[j])) / max(1, len(bag(old[i]) | bag(new[j]))), j) for j in b), default=(0, 0))
            if best[0] >= 0.4:
                b.remove(best[1])
                yield i, best[1]


def seconds(text):
    m = re.fullmatch(r"\s*(\d+)\s*([a-z]+)\s*", text.lower())
    return int(m[1]) * SPAN[stem(m[2])] if m and stem(m[2]) in SPAN else None


def subject(note, value, repo):
    return {w for w in plain(note) if not w[0].isdigit() and w not in WORDS} - value - UNITS - FAINT - set(plain(repo))


def scope(note):
    """Words that say where or for whom something holds: those of the phrase after "in", "at", "for", "on" ..."""
    out = set()
    for m in re.finditer(r"\b(?:in|at|for|on|inside|within|with|under|among)\s+((?:[\w'-]+\s*){1,4})", note, re.I):
        for t, *_ in toks(m[1]):
            out.add(t)
    return out


def cover(about, line, ctx):
    own = set(plain(line))
    a, b = about & own, (about & (ctx[0] | ctx[1] | frozenset(plain(ctx[2])))) - own
    return len(a) + 0.5 * len(b), len(a | b)


def context(p, lines):
    return contexts_of(p, tuple(lines))


def way_c(at, day, whole, opt):
    marks = [m for s in re.split(r"(?<=[.!?;])\s+", whole) if (m := one(at, day, s, opt))]
    return marks[0] if len(marks) == 1 else None


def one(at, day, note, opt):
    if PAST.search(note) or TOLD.search(note):
        return None
    repo, said = os.path.basename(at), {t for t, *_ in toks(note)}
    values = {t for t, _, _, v in toks(note) if v}
    if opt.gate and not values:
        return None
    near = []
    about = subject(note, frozenset(), repo)
    for p, lines in files(at).items():
        k = max((cover(about, x, c)[1] for x, c in zip(lines, context(p, lines))), default=0)
        if k:
            near.append((k, p))
    out = []
    for _, p in sorted(near, key=lambda x: (-x[0], x[1]))[: opt.files]:
        old, new = then(at, day, p), files(at)[p]
        if not old:
            continue
        octx = context(p, old)
        for i, j in rewritten(old, new):
            ds = differ(old[i], new[j])
            gone, came = [x for a, _, _ in ds for x in a if x[0] not in STOP], [x for _, b, _ in ds for x in b if x[0] not in STOP]
            gv, cv = {x[0] for x in gone}, {x[0] for x in came}
            if not gv or not cv - gv or not all(inside(x, said) for x in gv) or all(inside(x, said) for x in cv):
                continue
            digits = lambda xs: any(x[0].isdigit() or x in WORDS for x in xs)  # noqa: E731
            if digits(gv) != digits(cv) or cv & {"half", "quarter", "past", "noon", "midnight"} or opt.gate and not gv & values and not digits(gv):
                continue
            ctx = octx[i]
            subj = subject(note, gv, repo)
            score, shared = cover(subj, old[i], ctx)
            if not subj or shared < opt.part * len(subj) or shared < opt.shared and shared < len(subj) or apart(note, old[i], ctx):
                continue
            alone = subject(old[i], gv, repo) - said
            if len(alone) > (shared if opt.alone < 0 else opt.alone):
                continue
            around = frozenset(plain(old[i])) | ctx[0] | ctx[1] | frozenset(plain(ctx[2])) | frozenset(plain(repo))
            if opt.names and any(not inside(x, around) for x in values if x not in gv and x not in UNITS):
                continue
            if opt.scope and any(not inside(w, around) for w in scope(note) & subj):
                continue
            has = lambda x: all(inside(g, {t for t, *_ in toks(x)}) for g in gv)  # noqa: E731
            rival = [cover(subj, x, c)[0] for q, ls, cs in [(p, old, octx)] + [(q, ls, context(q, ls)) for q, ls in files(at).items() if q != p] for k, (x, c) in enumerate(zip(ls, cs)) if (q, k) != (p, i) and has(x)]
            if max(rival, default=-1) >= score:
                continue
            a, b = toks(old[i]), toks(new[j])
            wide = lambda t, xs, s: s[min(x[1] for x in xs): max(x[2] for x in xs)]  # noqa: E731
            was, now = wide(a, gone, old[i]), wide(b, came, new[j])
            unit = lambda s, e: (re.match(r"\s*([a-z]+)", s[e:]) or [""])[0]  # noqa: E731
            su, nu = seconds(was if re.search("[a-z]", was) else was + unit(old[i], max(x[2] for x in gone))), seconds(now if re.search("[a-z]", now) else now + unit(new[j], max(x[2] for x in came)))
            if su is not None and su == nu:
                continue
            out.append((score, p, j + 1, now, new[j]))
    if not out:
        return None
    out.sort(reverse=True)
    if len(out) > 1 and out[0][0] == out[1][0]:
        return None
    return out[0][1:]


KIND = [("time", r"\b\d{1,2}:\d\d\b"), ("sum", r"(?:€|\$|£|\b(?:eur|usd|chf|gbp)\b)\s?[\d.,]*\d|\b\d[\d.,]*\s?(?:€|eur\b|euros?\b|usd\b|chf\b|gbp\b)"),
        ("day", r"\b(?:mon|tues|wednes|thurs|fri|satur|sun)days?\b"), ("span", r"\b\d+\s?(?:ms|s|seconds?|min|minutes?|h|hours?|days?|weeks?|months?|years?)\b"),
        ("size", r"\b\d+\s?(?:kb|mb|gb|tb|mi|gi)\b"), ("share", r"\b\d[\d.]*\s?(?:%|percent)"), ("number", r"(?<![\w.:])\d[\d,.]*\b")]


def kinds(text):
    out, t = {}, text.lower()
    for k, r in KIND:
        for m in re.finditer(r, t):
            v = re.sub(r"[\s,€$£]|eur(?:os?)?|usd|chf|gbp", "", m[0]).rstrip(".s")
            out.setdefault(k, set()).add(re.sub(r"^(\d+)(sec|min|hour|day|week|month|year|h|m)\w*", r"\1\2", v))
        t = re.sub(r, " ", t)
    return out


@functools.lru_cache(None)
def last(at, p):
    return int(git(at, "log", "-1", "--format=%ct", "--", p).strip() or 0)


def way_b(at, day, note, opt):
    if PAST.search(note):
        return None
    k = kinds(note)
    values = {t for t, *_ in toks(note) if t[0].isdigit() or t in DAYS}
    best = []
    for p, lines in files(at).items():
        for i, (x, c) in enumerate(zip(lines, contexts(at, p))):
            lk = kinds(x)
            both = [y for y in k if y in lk]
            if not both or apart(note, x, c):
                continue
            score, shared, about = fit(note, values, x, c)
            if shared >= opt.shared or shared >= opt.part * len(about) and shared:
                best.append((score, p, i + 1, all(k[y] & lk[y] for y in both), "/".join(sorted(v for y in both for v in lk[y] - k[y])), x))
    if not best:
        return None
    top = max(b[0] for b in best)
    first = [b for b in best if b[0] == top]
    if any(b[3] for b in first) or last(at, first[0][1]) <= day:
        return None
    return first[0][1], first[0][2], first[0][4], first[0][5]


def way_a(at, day, note, opt):
    best = (0, None)
    about = set(plain(note))
    for p, lines in files(at).items():
        s = max((fit(note, set(), x, c)[1] for x, c in zip(lines, contexts(at, p))), default=0)
        best = max(best, (s, p), key=lambda y: y[0])
    if best[1] and best[0] >= max(2, 0.5 * len(about)) and last(at, best[1]) > day:
        return best[1], 0, "", ""
    return None


def flat(s):
    return " ".join(t for t, *_ in toks(str(s)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("notes")
    ap.add_argument("--way", nargs="+", default=["A", "B", "C"])
    ap.add_argument("--sets", nargs="+")
    ap.add_argument("--show", action="store_true")
    ap.add_argument("--files", type=int, default=6)
    ap.add_argument("--shared", type=int, default=2)
    ap.add_argument("--part", type=float, default=0.5)
    ap.add_argument("--alone", type=int, default=99)
    ap.add_argument("--names", type=int, default=1)
    ap.add_argument("--scope", type=int, default=1)
    ap.add_argument("--gate", type=int, default=1)
    a = ap.parse_args()
    rows = [r for r in json.load(open(a.notes, encoding="utf-8")) if not a.sets or r["set"] in a.sets]
    for w in a.way:
        got = collections.defaultdict(collections.Counter)
        for r in rows:
            m = {"A": way_a, "B": way_b, "C": way_c}[w](r["at"], r["day"], r["text"], a)
            want = r["want"]
            if want is None:
                k = "holds, MARKED" if m else "holds, silent"
            elif isinstance(want, str):
                k = f"{want}, marked" if m else f"{want}, silent"
            else:
                k = "outdated, missed" if not m else "outdated, right" if m[0] == want[0] and (w == "A" or set(flat(want[1]).split()) & set(flat(m[2]).split())) else "outdated, WRONG mark"
            got[r["set"]][k] += 1
            if a.show and (k in ("holds, MARKED", "outdated, WRONG mark", "outdated, missed") or k.endswith(", marked")):
                print(f"{w} {k} | {r['set']}/{r['repo']} | {r['text']}\n      want {want} got {m}")
        print("way", w)
        for s, c in got.items():
            print("  ", s, dict(sorted(c.items())))


if __name__ == "__main__":
    sys.setrecursionlimit(10000)
    main()
