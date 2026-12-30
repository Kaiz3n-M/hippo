"""The edits of commits, as an agent's Edit tool would have made them: a path, old text, new text, and what stands above (`where`).

Also what hippo-mem would do with them before any search: which lines changed, and where in the file they stand. src/edit.rs does the same."""
import collections
import difflib
import re
import subprocess

SKIP = re.compile(r"(^|/)node_modules/|\.(lock|svg|snap|min\.js|map|ipynb|csv|jsonl)$|(package-lock|pnpm-lock|npm-shrinkwrap)[^/]*$")


def git(at, *a):
    return subprocess.run(["git", "-C", at, *a], capture_output=True, check=True).stdout.decode("utf-8", "replace")


def commits(at, first, last="HEAD"):
    """(id, unix time), the oldest first, without merges."""
    span = f"{first}..{last}" if first else last
    return [(c, int(t)) for c, t in (x.split() for x in git(at, "log", "--reverse", "--no-merges", "--format=%H %ct", span).splitlines())]


def edits(at, commit):
    """Every hunk of a commit in a file that was there before. `moved`: its path is new, so only a look at the whole change sees it, no edit."""
    out, gone, made = [], [], []
    for part in git(at, "-c", "core.quotepath=off", "show", "-M20%", "-U3", "--format=", commit).split("\ndiff --git ")[0:]:
        new = re.search(r"^\+\+\+ b/(.*)$", part, re.M)
        was = re.search(r"^--- a/(.*)$", part, re.M)
        body = lambda c: "\n".join(x[1:] for x in part.split("\n") if x[:1] == c and x[:3] not in ("+++", "---"))  # noqa: E731, B023
        if was and not new and not SKIP.search(was[1]):
            gone.append((was[1].rstrip("\t"), body("-")))
        elif new and not was and not SKIP.search(new[1]):
            made.append((new[1].rstrip("\t"), body("+")))
        if not new or re.search(r"^--- /dev/null$", part, re.M) or SKIP.search(new[1]):
            continue
        path, text = new[1].rstrip("\t"), None
        for h in re.split(r"^(?=@@ -)", part, flags=re.M)[1:]:
            head, _, body = h.partition("\n")
            lines = [x for x in body.split("\n") if x[:1] in (" ", "+", "-")]
            old, new_ = [x[1:] for x in lines if x[0] != "+"], [x[1:] for x in lines if x[0] != "-"]
            if text is None:
                text = git(at, "show", f"{commit}:{path}").split("\n")
            start = int(re.search(r"\+(\d+)", head)[1])
            out.append({"path": path, "old": "\n".join(old), "new": "\n".join(new_), "line": start, "file": text, "moved": f"--- a/{path}" not in part})
    # A file written anew under another name.
    for path, old in gone:
        to = max(made, key=lambda m: len(set(bare(old)) & set(bare(m[1]))), default=None)
        if to and len(old) < 20_000 and 2 * len(set(bare(old)) & set(bare(to[1]))) > len(set(bare(old))):
            out.append({"path": path, "old": old, "new": to[1], "line": 1, "file": old.split("\n"), "moved": True})
    return out


def bare(s):
    return re.findall(r"\w+", s.lower())


PROSE = (".md", ".mdx", ".txt", ".rst", ".adoc")
ALONE = re.compile(r"\s*(#|\||```|[-*+] |\d+[.)] |>|$|[^\W\d][^.:;!?]{0,40}: \S)")


def units(path, lines, first):
    """(text, line): the lines of a file; in prose, the sentences of its paragraphs and points, however they are wrapped."""
    if not path.endswith(PROSE):
        return [(x.strip(), first + i) for i, x in enumerate(lines)]
    out, text, at = [], "", first

    def close():
        for x in re.split(r"(?<=[.!?;])\s+(?=\S)", text.strip()):
            if x:
                out.append((x, at))
    for i, x in enumerate(lines):
        if ALONE.match(x) or not text:
            close()
            text, at = x.strip(), first + i
        else:
            text += " " + x.strip()
        if x.lstrip()[:1] in ("#", "|"):
            close()
            text = ""
    close()
    return out


def changed(e):
    """[(old, new or "", line in the new file)]: what was removed or replaced and says something else now."""
    old, new, f, n = e["old"].split("\n"), e["new"].split("\n"), e["file"], e["line"] - 1
    if e["path"].endswith(PROSE) and not e["moved"]:
        # The sentence may begin above the edit and end below it.
        a, b = n, n + len(new)
        while a > max(0, n - 8) and not ALONE.match(f[a]):
            a -= 1
        while b < min(len(f), n + len(new) + 8) and not ALONE.match(f[b]):
            b += 1
        old, new, n = f[a:n] + old + f[n + len(new):b], f[a:b], a
    old, new = units(e["path"], old, n + 1), units(e["path"], new, n + 1)
    left, had = {" ".join(bare(x)) for x, _ in new}, {" ".join(bare(x)) for x, _ in old}
    came = [(i, x) for i, x in enumerate(new) if " ".join(bare(x[0])) not in had]
    out = []
    for i, (o, at) in enumerate(old):
        w = bare(o)
        if " ".join(w) in left or len(w) < 2:
            continue
        like = lambda x: difflib.SequenceMatcher(None, w, bare(x[1][0]), autojunk=False).ratio()  # noqa: E731, B023
        best = max(came, key=like, default=None)
        if best and like(best) >= 0.3:
            out.append((o, best[1][0], best[1][1]))
        else:
            out.append((o, "", min(at, len(f))))
    return out


def cut(o, n):
    """The old text without the words that went."""
    a, b = re.findall(r"\w+(?:[.,:]\w+)*|\W+", o), {x.lower() for x in re.findall(r"\w+(?:[.,:]\w+)*", n)}
    return re.sub(r"\s+", " ", "".join(x for x in a if not x[0].isalnum() or x.lower() in b)).strip()


def where(e, line):
    """What stands above a line: the headings of a document, else the lines it is indented under."""
    f, i = e["file"], min(line - 1, len(e["file"]) - 1)
    out = []
    if e["path"].endswith((".md", ".mdx", ".rst", ".adoc")):
        level, fence = 7, False
        for x in reversed(f[:max(i, 0)]):
            if x.startswith("```"):
                fence = not fence
            m = re.match(r"(#{1,6})\s+(.*)", x)
            if m and not fence and len(m[1]) < level:
                level = len(m[1])
                out.append(m[2].strip())
        out = out[:2]
    else:
        depth = lambda x: len(x) - len(x.lstrip())  # noqa: E731
        at = depth(f[i]) if 0 <= i < len(f) and f[i].strip() else 99
        for x in reversed(f[:max(i, 0)]):
            if x.strip() and depth(x) < at and re.search(r"\w", x):
                at = depth(x)
                out.append(x.strip())
            if not at or len(out) == 3:
                break
        if e["path"].endswith((".toml", ".ini", ".cfg", ".conf")):
            out += [x.strip() for x in reversed(f[:max(i, 0)]) if re.match(r"\s*\[.+\]\s*$", x)][:1]
    return " > ".join(reversed([x[:80] for x in out]))


def brought(at, ids, file, value):
    """The last of these commits that brought `value` into `file`, whatever the file was called then."""
    flat = lambda x: re.sub(r"\s+", " ", x)  # noqa: E731
    name, last = file, None
    for c in reversed(ids):
        for part in git(at, "-c", "core.quotepath=off", "show", "-M20%", "-U0", "--format=", c).split("diff --git ")[1:]:
            new, old = re.search(r"^\+\+\+ b/(.*)$", part, re.M), re.search(r"^--- a/(.*)$", part, re.M)
            moved = re.search(r"^rename from (.*)\nrename to (.*)$", part, re.M)
            if name not in (new and new[1], moved and moved[2]):
                continue
            came = flat("\n".join(x[1:] for x in part.split("\n") if x[:1] == "+" and x[:3] != "+++"))
            gone = flat("\n".join(x[1:] for x in part.split("\n") if x[:1] == "-" and x[:3] != "---"))
            if any(came.count(v) > gone.count(v) for v in {flat(x).strip() for x in value.split("\n")}):
                return c
            last = last or (c if came else None)
            name = moved[1] if moved else old[1] if old else name
            break
    return last
