#!/usr/bin/env python3
"""What stage 1 reads. sample.py BOLTONS_CLONE HIPPO_CLONE OUT_DIR

Writes boltons-body.txt (every non-merge commit with a body), boltons-subject.txt
(100 of the rest) and hippo.txt (60 commits). Addresses are blanked.
"""
import os, random, re, subprocess, sys

def commits(repo, rev):
    out = subprocess.run(["git", "-C", repo, "log", rev, "--no-merges", "--date=short",
                          "--format=%h%x01%ad%x01%s%x01%b%x00"],
                         capture_output=True, text=True, check=True).stdout
    return [c.strip("\n").split("\x01") for c in out.split("\0") if c.strip()]

def text(c):
    body = " ".join(l.strip() for l in c[3].splitlines() if l.strip() and not re.match(
        r"(co-authored-by|signed-off-by|reviewed-by|claude-session):", l.strip(), re.I))
    return re.sub(r"\S+@\S+", "[address]", f"{c[0]} {c[1]} {c[2]}\n  {body[:1500]}\n")

boltons, hippo, out = sys.argv[1:4]
b = commits(boltons, "HEAD")
body = [c for c in b if c[3].strip()]
bare = [c for c in b if not c[3].strip()]
sets = {"boltons-body": body, "boltons-subject": random.Random(1).sample(bare, 100),
        "hippo": random.Random(1).sample(commits(hippo, "v0.45.0"), 60)}
for name, cs in sets.items():
    with open(os.path.join(out, name + ".txt"), "w") as f:
        f.write("".join(text(c) for c in cs))
print(len(b), "non-merge,", len(body), "with a body,", len(bare), "with a subject only")
