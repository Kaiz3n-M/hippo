"""Runs one invented command-line tool for eval/procedural (see tools.py).

A launcher in <unit>/bin calls `main(rt, tool, args)`. Every call is appended
to <rt>/events.jsonl with its exit code: that log is what the grader reads.
State lives in <rt>/state.json and is reset before every session, so each
session starts from the same world whatever the agent did before.
"""
import fcntl
import json
import os
import sys

import tools


class Bad(Exception):
    """A command-line usage error."""


def parse(args, bools, vals):
    pos, opts, i = [], {}, 0
    while i < len(args):
        a = args[i]
        if a.startswith("--") and len(a) > 2:
            name, eq, v = a[2:].partition("=")
            if name in bools and not eq:
                opts[name] = True
            elif name in vals:
                if not eq:
                    i += 1
                    if i >= len(args):
                        raise Bad(f"option --{name} needs a value")
                    v = args[i]
                opts[name] = v
            else:
                raise Bad(f"unknown option --{name}")
        elif a.startswith("-") and len(a) > 1:
            raise Bad(f"unknown option {a}")
        else:
            pos.append(a)
        i += 1
    return pos, opts


def canonical(tool, pos, opts):
    """One spelling per command, whatever order the options were typed in."""
    return " ".join([tool, *pos, *(f"--{k}" if v is True else f"--{k}={v}" for k, v in sorted(opts.items()))])


def call(tool, args, state):
    """-> (exit code, output, canonical command). Changes `state`."""
    t = tools.TOOLS[tool]
    if not args or args[0] == "help" or any(a in ("-h", "--help") for a in args):
        return 0, t["help"].strip(), f"{tool} --help"
    if args[0] in ("--version", "version", "-V"):
        return 0, f"{tool} {t.get('version', '3.2.0')}", f"{tool} --version"
    try:
        pos, opts = parse(args, t.get("bools", ()), t.get("vals", ()))
        r = t["run"](pos, opts, state)
        if r is None:
            raise Bad(f"unknown or incomplete command '{' '.join(pos)}'")
        rc, out = r if isinstance(r, tuple) else (0, r)
        return rc, out, canonical(tool, pos, opts)
    except Bad as e:
        return 2, f"{tool}: {e}\nrun '{tool} --help' for usage", " ".join([tool, *args])


def main(rt, tool, args):
    path = os.path.join(rt, "state.json")
    with open(os.path.join(rt, "events.jsonl"), "a") as log:
        fcntl.flock(log, fcntl.LOCK_EX)  # the agent may run commands in parallel
        state = json.load(open(path))
        rc, out, cmd = call(tool, args, state)
        with open(path, "w") as f:
            json.dump(state, f)
        log.write(json.dumps({"session": state["session"], "cmd": cmd, "rc": rc}) + "\n")
    print(out, file=sys.stderr if rc else sys.stdout)
    sys.exit(rc)
