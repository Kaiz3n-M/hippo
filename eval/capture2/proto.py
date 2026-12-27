"""The stage `capture` in Python, to try wordings and sizes without a build: the prompt is read out of src/model/capture.rs, the pieces, the checks and
the store are as there, only the nearest memories come from a plain search by words.   proto.py ARM PROJECT   (settings from the environment, below)"""
import collections
import json
import math
import os
import re
import sys
import time

from gen import read
from llm import ask, path, save

HERE = os.path.dirname(os.path.abspath(__file__))
PIECE, OUTPUT, MODEL = int(os.environ.get("PIECE", 12000)), int(os.environ.get("OUTPUT", 0)), os.environ.get("MODEL", "haiku")
SRC = open(os.environ.get("PROMPT", os.path.join(HERE, "../../src/model/capture.rs")), encoding="utf-8").read()


def rust(name):
    s = re.search(r"const " + name + r': &str = "((?:[^"\\]|\\.)*)";', SRC, re.S)[1]  # to the first quote that is not escaped
    return re.sub(r"\\\n\s*", "", s).replace('\\"', '"').replace("\\u{2026}", "…")


SYSTEM, TASK = rust("SYSTEM"), rust("TASK")
assert TASK.endswith("when nothing qualifies.") and SYSTEM.endswith("nothing else."), "the prompt was cut"
WHO = {"user": "developer", "assistant": "assistant", "tool": "tool"}
STEERS = re.compile(r"\b(?:always|prefers?|wants?|likes|insists|should|must|do not|don't|assistants?|agents?)\b|\bnever (?:\w+lly )?(?!\w+lly\b)\w*[^\Wsd]\b", re.I)
DATES = re.compile(r"\b\d{4}-\d{2}(-\d{2})?\b|\b\d{1,2}(st|nd|rd|th)? (of )?(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\b(,? \d{4}\b)?|\b(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]* \d{1,2}(st|nd|rd|th)?\b(,? \d{4}\b)?|\b(jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]* \d{4}\b", re.I)
bare = lambda s: "".join(c for c in s.lower() if c.isalnum())  # noqa: E731
numbers = lambda s: {w.lstrip("0").lower() for w in re.split(r"\W|_", s) if any(c.isdigit() for c in w)} - {""}  # noqa: E731
words = lambda s: {w[:6] for w in re.findall(r"\w+", s.lower()) if len(w) > 2}  # noqa: E731


def cut(t, n):
    return t if len(t) <= n else t[:n * 2 // 3] + " […] " + t[-(n // 3):]


def shown(e):
    if e["who"] == "tool":
        return cut(e["call"], 160) + ("\n" + cut(e["text"], OUTPUT) if OUTPUT else "")
    return cut(e["text"], 2500 if e["who"] == "user" else 1500)


def fence(tag, attrs, t):
    return f"<{tag}{attrs}>{t.replace('</', '< /')}</{tag}>\n"


def pieces(entries):
    out, cur, size = [], [], 0
    for i, e in enumerate(entries):
        if e["who"] == "user":
            j = next((k for k in range(i + 1, len(entries)) if entries[k]["who"] == "user"), len(entries))
            s = sum(len(shown(x)) + 40 for x in entries[i:j])
            if cur and size + s > PIECE:
                out.append(cur)
                cur, size = [], 0
            size += s
        cur.append(e)
    return out + [cur]


def near(store, piece, own):
    idf = collections.Counter(w for m in store for w in words(m["text"]))
    score = collections.Counter()
    for e in piece:
        if e["who"] != "tool":
            r = sorted(store, key=lambda m: -sum(math.log(1 + len(store) / idf[w]) for w in words(m["text"]) & words(e["text"])))[:4]
            for k, m in enumerate(r):
                score[m["id"]] += 1 / (k + 1)
    mine = [m for m in store if m["id"] in own][-20:]
    rest = [m for m in sorted(store, key=lambda m: -score[m["id"]]) if score[m["id"]] and m not in mine][:40 - len(mine)]
    return sorted(mine + rest, key=lambda m: (m["at"], m["id"]))


def main(arm, proj):
    data, store, gone, n, refused, calls = read(path("material", f"{proj}.json")), [], [], 0, [], 0
    for s in data["sessions"]:
        own, before = set(), []
        day = s["date"]
        at = int(time.mktime(time.strptime(day + " 12", "%Y-%m-%d %H")))
        wd = time.strftime("%A", time.strptime(day, "%Y-%m-%d"))
        for piece in pieces(s["entries"]):
            nr = near(store, piece, own)
            t = ("Already stored:\n" + "".join(fence("memory", f' id="{m["id"]}" date="{m["day"]}"' + (' from="this session"' if m["id"] in own else ""), cut(m["text"], 400)) for m in nr) + "\n") if nr else ""
            t += ("Said before, read already (only to understand what follows):\n" + "".join(fence("earlier", f' who="{WHO[e["who"]]}"', cut(e["text"], 500)) for e in before) + "\n") if before else ""
            t += f'<session date="{day}" weekday="{wd}">\n' + "".join(fence("entry", f' n="{i + 1}" who="{WHO[e["who"]]}"', shown(e)) for i, e in enumerate(piece)) + "</session>\n\n" + TASK
            r = ask("proto", MODEL, SYSTEM, t, rep=int(os.environ.get("REP", 0)))
            calls += 1
            try:
                d = json.loads(r[r.index("{"):r.rindex("}") + 1])
            except ValueError:
                print("not JSON", r[:200])
                continue
            for f in d.get("facts", []):
                for k in ("n", "replaces"):
                    f[k] = int(f[k]) if str(f.get(k)).strip().isdigit() else None
                e = piece[f["n"] - 1] if isinstance(f.get("n"), int) and 0 < f["n"] <= len(piece) else None
                old = next((m for m in nr if m["id"] == f.get("replaces")), None)
                text = " ".join(str(f.get("text", "")).split())
                there = set().union(*(numbers(x["text"] + x["call"]) for x in piece + before), numbers(old["text"]) if old else set())
                why = ("shape" if not e or e["who"] == "tool" and not OUTPUT or not 10 <= len(text) <= 600 else
                       "quote" if len(bare(f.get("quote") or "")) < 6 or bare(f["quote"]) not in bare(shown(e)) else
                       "number" if any(not any(w in x for x in there) for w in numbers(DATES.sub(" ", text))) else
                       "not theirs" if e["who"] != "user" and (f.get("kind") == "wish" or f.get("about") == "user" or STEERS.search(text)) else None)
                if why:
                    refused.append([why, day, f])
                    continue
                if f.get("file") and f["file"] not in text and any(f["file"] in x["call"] + x["text"] for x in piece):
                    text = text.rstrip(".") + f" (from {f['file']})"
                if old and f.get("was"):
                    text = text.rstrip(".") + f". Until {day}: {f['was'].rstrip('.')}." + "".join(" Until " + x.strip() for x in old["text"].split(" Until ")[1:3] if re.match(r"\d{4}-", x))
                n += 1
                if old and old in store:
                    store.remove(old)
                    gone.append({**old, "by": n})
                store.append({"id": n, "text": text, "at": at, "day": day, "source": "session", "about": f.get("about"), "raw": f})
                own.add(n)
            for i in d.get("drop") or []:
                store = [m for m in store if m["id"] != i or i not in own]
            before = [e for e in piece if e["who"] != "tool"][-4:]
    save(path("stores", f"{arm}-{proj}", "proto.json"), {"live": store, "gone": gone, "refused": refused})
    print(arm, proj, len(store), "live", len(gone), "replaced", len(refused), "refused", collections.Counter(r[0] for r in refused), calls, "calls")


if __name__ == "__main__":
    for p in sys.argv[2].split(","):
        main(sys.argv[1], p)
