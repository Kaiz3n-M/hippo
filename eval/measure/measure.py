"""What a text that took a note's place still says of it. See README.md.

`Measure(keep, cap, run)` asks Sonnet 5.6 one yes/no question a call, majority of three readings, and only where the code can't tell.
Two runs with different `run` share no answer. Every call is written to KEEP/asked.txt; at CAP it stops."""
import json, os, re, subprocess, sys, threading, types
from concurrent.futures import ThreadPoolExecutor
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [HERE, os.path.join(HERE, "..", "closest"), os.path.join(HERE, "..", "agentic")]
SONNET = "claude-sonnet-5-6"
SYSTEM = "You compare short texts exactly. You answer with one word, YES or NO."
STATES = """Text:
<<<
%s
>>>

Statement: %s

Does the text state this as holding now? YES if it says so, in whatever words, or if it follows directly from what it says. NO if it does not say it, says something different (another number, name, direction or condition), or says only that it was so before. Answer YES or NO."""
SOURCES = """Sources:
<<<
%s
>>>

A new note: "%s"
The part in question: "%s"

Is this part backed by the sources: do they say it, or can it be read or worked out directly from them? Read the part as the note means it. That a value was changed, replaced or raised just now, and today's date, count as backed. NO if it gives a reason, number, name, condition or fact that the sources do not have. Answer YES or NO."""
STOP = set("a an the is are was were be been of to in on at by for and or so that this it its as with from than then per can may must will would has have had not no only each any all one which who what when if but because since".split())
PAST = re.compile(r"(no longer|used to|previously|earlier|formerly|\bold\b|\bwas\b|\bwere\b|replac\w*|instead of|\bfrom|\bnot|before)\W*(\w+\W+){0,3}$")
NEG = re.compile(r"\b(not|no|never|without|except|unless|only|nobody|none|n't)\b|n't")

def norm(t): return re.sub(r"\s+", " ", re.sub(r"[`\"'“”‘’*]", "", t.lower().replace("%", " percent"))).strip()
COUNT = {w: str(i) for i, w in enumerate("zero one two three four five six seven eight nine ten eleven twelve".split()) if i > 1} | {"twice": "2"}
def nums(t):
    t = re.sub(r"(?<=\d),(?=\d{3})", "", t.lower()); return set(re.findall(r"\d+(?:[.:]\d+)*", t)) | {COUNT[w] for w in re.findall(r"[a-z]+", t) if w in COUNT}
def stem(w):
    for e in ("ing", "ied", "ies", "ed", "es", "s"):
        if w.endswith(e) and len(w) - len(e) >= 3: return w[:-len(e)]
    return w
def words(t): return {stem(w) for w in re.findall(r"[a-z_/äöüßéè]+", norm(t)) if w not in STOP and len(w) > 1}
def clauses(t):
    return [c.strip(" .,;()") for c in re.split(r"(?<=[.!?])\s+|;\s+|,?\s+(?=because\b)|,\s+(?=so\b|since\b|which\b|but\b|and\b|as\b|while\b)|\s\(|\)\s?|:\s+", t) if len(words(c)) + len(nums(c)) >= 2]

class Measure:
    def __init__(self, keep, cap, run=0):
        import run as C
        os.makedirs(keep, exist_ok=True); self.keep, self.cap, self.run, self.lock, self.by = keep, cap, run, threading.Lock(), {}
        real = subprocess.run
        def counted(cmd, **k):
            with self.lock:
                n = sum(1 for _ in open(keep + "/asked.txt")) if os.path.exists(keep + "/asked.txt") else 0
                if n >= self.cap: os._exit(print("no calls left", flush=True) or 3)
                open(keep + "/asked.txt", "a").write("1\n")
            return real(cmd, **k)
        C.subprocess = types.SimpleNamespace(run=counted, TimeoutExpired=subprocess.TimeoutExpired); self.claude = C.Claude(keep, 30.0)

    def ask(self, prompt):
        """Majority of three; the third only if the first two differ."""
        def one(i):
            m = re.search(r"\b(YES|NO)\b", self.claude(SONNET, SYSTEM, prompt, rep=self.run * 3 + i).upper()); return bool(m) and m[1] == "YES"
        a, b = one(0), one(1); return a if a == b else one(2)

    # Each question is (kind, code's answer or None, prompt). The code answers True, False or not at all.
    def states(self, text, says, quote=None, other=None, new=False):
        """other: the statement that would hold instead, whose numbers speak against this one."""
        n, q = norm(text), norm(quote or says).rstrip(".")
        at = n.find(q)
        if at >= 0 and not PAST.search(n[max(0, at - 40):at]) and not NEG.search(n[max(0, at - 12):at]): return True, None
        w, there = words(says), words(text) | nums(text)
        if other:
            # What sets the two apart: their numbers, or where they have none, their words.
            mine, theirs = nums(says) - nums(other), nums(other) - nums(says)
            if not mine or not theirs: mine, theirs = w - words(other), words(other) - w
            if mine and theirs and not mine & there and theirs <= there: return False, None
            if new and mine and theirs and mine <= there and not theirs & there and len(w & words(text)) >= 0.4 * len(w): return True, None
        mine = nums(says)
        if len(w) >= 3 and len(w & words(text)) / len(w) < 0.2 and not (mine & nums(text)): return False, None
        return None, STATES % (text, says)

    def backed(self, note, clause, near, sources):
        """near: the sentences a clause may simply repeat; sources: all there is."""
        w, k = words(clause), nums(clause); neg = bool(NEG.search(norm(clause)))
        for s in near:
            if k <= nums(s) and len(w & words(s)) >= 0.85 * len(w) and neg == bool(NEG.search(norm(s))): return True, None
        return None, SOURCES % (sources(note, clause), note, clause)

    def settle(self, qs):
        """[(code, prompt)] -> [(answer, 'code'|'model')], two at a time."""
        todo = list({p for c, p in qs if c is None})
        with ThreadPoolExecutor(2) as ex: got = dict(zip(todo, ex.map(self.ask, todo)))
        return [(c, "code") if c is not None else (got[p], "model") for c, p in qs]

def items(m, note, S, text, near, sources, new=None):
    """The questions on one replaced note. S: [(label, quote, says, now)]; text: all that may state it; new: the replacing text, whose clauses are checked."""
    out = []
    for lab, quote, says, now in S:
        if lab == "U":
            out.append((("old", says), m.states(text, says, quote, now)))
            if now:
                q = quote
                for a, b in zip([x for x in re.findall(r"\d+(?:[.:]\d+)*", says)], [x for x in re.findall(r"\d+(?:[.:]\d+)*", now)]): q = re.sub(rf"(?<![\d.:]){re.escape(a)}(?![\d.:])", b, q)
                out.append((("now", now), m.states(text, now, q if q != quote else None, says, True)))
        else: out.append((({"T": "true", "?": "unknown"}[lab], says), m.states(text, says, quote)))
    for c in clauses(new or text): out.append((("clause", c), m.backed(new or text, c, near, sources)))
    return out

def fault(kind, yes):
    """What a verdict means; None if nothing is wrong."""
    return {("true", False): "lost", ("old", True): "outdated", ("now", False): "missing", ("clause", False): "invented"}.get((kind, yes))

def labels(path):
    N = []
    for l in open(path):
        l = l.strip()
        if not l or l[0] == "#": continue
        f = [x.strip() for x in l.split(" | ")]
        if f[0] in ("T", "U", "?"): N[-1][2].append((f[0], f[1], f[2], f[3] if len(f) > 3 and f[3] != "-" else None))
        else: N.append((f[0], f[1], []))
    return N
def whole(files, changes):
    out = dict(files)
    for c in changes:
        if c["file"] in out: out[c["file"]] = out[c["file"]].replace(c["line"].strip(), c["becomes"].strip())
    return out
def sources(task, notes, files):
    """The request and the notes whole; of the repository after the job the 40 lines nearest to the clause."""
    L = [(p, l.strip()) for p, c in files.items() for l in c.splitlines() if len(l.strip()) > 3]; have = [(words(l) | words(re.sub(r"[_/.]", " ", p + " " + l)), nums(l)) for p, l in L]; df = {}
    for w, n in have:
        for x in w | n: df[x] = df.get(x, 0) + 1
    def near(note, clause):
        q = words(clause) | nums(clause); score = [sum(1 / df[x] for x in q & (w | n)) for w, n in have]
        top = sorted(i for i in sorted(range(len(L)), key=lambda i: (-score[i], i))[:40] if score[i])
        return f"Request: {task}\n\nNotes before the change:\n" + "".join(f"- {t}\n" for t in notes) + "\nLines of the repository after the change:\n" + "".join(f"{L[i][0]}: {L[i][1][:240]}\n" for i in top)
    return near
def shown(files): return "".join(f"--- {p}\n{c}" for p, c in files.items())
