#!/usr/bin/env python3
"""Each hard near miss on the untouched files, its right solution and its misapplied one."""
import os
import sys

sys.dont_write_bytecode = True
H = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, H + "/../small/test")
import material as M  # noqa: E402

bad = 0
for n in sorted(os.listdir(H + "/near")):
    d, files = f"{H}/near/{n}", f"{H}/../small/test/material/{n}/files"
    got = [M.verdict(d, "hard", folder=files)[0], M.verdict(d, "hard", f"{d}/checks/hard/right", files)[0], M.verdict(d, "hard", f"{d}/checks/hard/misapplied", files)[0]]
    ok = got[1:] == [["right"], ["misapplied"]] and got[0] != ["right"]
    bad += not ok
    print(n, "ok" if ok else "BAD", got)
sys.exit(bool(bad))
