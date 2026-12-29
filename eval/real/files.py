"""The files of a development project as they stood last, put together from what the tools showed in its sessions (paths inside the project only)."""
import os
import re
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "capture2"))
from llm import path, read  # noqa: E402

PATH = r"(?<![\w~/.:-])((?:[\w.-]+/)*[\w-]*\.?[\w-]+\.\w+|\.[a-z]\w+)(?![\w/(])"


def key(line):
    m = re.match(r"\s*[\"']?([\w.-]+)[\"']?\s*[:=]\s*\S", line)
    return m and m[1]


def tree(proj):
    """{path: text}. An edit takes out what it replaced; a setting that stands once in a file and is shown again with another value has changed."""
    out = {}

    def add(p, new, gone=()):
        if p.startswith(("/", "~", "..", "http")) or "node_modules" in p:
            return
        have, new = out.setdefault(p, []), [x for x in new if x.strip()]
        for x in gone:
            have[:] = [h for h in have if h.strip() != x.strip()]
        for x in new:
            if x in have:
                continue
            k = key(x)
            old = [h for h in have if k and key(h) == k]
            if len(old) == 1 and sum(key(n) == k for n in new) == 1:
                have[have.index(old[0])] = x
            else:
                have.append(x)
    for s in read(path("material", f"{proj}.json"))["sessions"]:
        for e in s["entries"]:
            call, rows = e["call"] or "", e["text"].split("\n")
            if e["who"] != "tool":
                continue
            m = re.match(r"(Read|Write|Edit) (\S+?),?(?: |$)", call)
            if m and m[1] == "Read":
                add(m[2], [re.sub(r"^\s*\d+(?:  ?|\t|→)", "", x) for x in rows])
            elif m:
                add(m[2], [re.sub(r"^[+ ]", "", x) for x in rows if not x.startswith(("-", "@@"))], [x[1:] for x in rows if x.startswith("-")] if m[1] == "Edit" else ())
            elif re.match(r"Bash: (cat|head|tail|sed -n|grep|rg)\b", call):
                named = re.findall(PATH, re.sub(r"'[^']*'|\"[^\"]*\"", "", call[6:].split("|")[0]))
                by = {}
                for x in rows:
                    g = re.match(r"([\w./-]+\.\w+)[:-]\d+[:-](.*)", x)
                    if g:
                        by.setdefault(g[1], []).append(g[2])
                    else:
                        for p in named:  # shown together: each holds it all
                            by.setdefault(p, []).append(re.sub(r"^\d+[:-]", "", x) if re.match(r"Bash: (grep|rg)", call) else x)
                for p, x in by.items():
                    add(p, x)
    return {k: "\n".join(v) for k, v in out.items() if v}
