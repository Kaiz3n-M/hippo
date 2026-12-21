"""Interprets one call of an invented command-line tool (see tools.py) for eval/procedural.

It runs inside the runner, not in the agent's sandbox: the launchers on the
agent's PATH only send their arguments here, so there is no source, state or
log for the agent to read. `state` is reset before every session, so each
session starts from the same world whatever the agent did before.
"""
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
        return 0, f"{tool} {t['version'](state) if 'version' in t else '3.2.0'}", f"{tool} --version"
    try:
        pos, opts = parse(args, t.get("bools", ()), t.get("vals", ()))
        r = t["run"](pos, opts, state)
        if r is None:
            raise Bad(f"unknown or incomplete command '{' '.join(pos)}'")
        rc, out = r if isinstance(r, tuple) else (0, r)
        return rc, out, canonical(tool, pos, opts)
    except Bad as e:
        return 2, f"{tool}: {e}\nrun '{tool} --help' for usage", " ".join([tool, *args])
