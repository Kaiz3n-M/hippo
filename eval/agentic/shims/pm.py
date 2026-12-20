#!/usr/bin/env python3
"""Offline stand-in for npm, pnpm, yarn and npx (installed under those names).

Logs every call to $EVAL_LOG/pm.jsonl so the scorer can see which package
manager the agent used, and does just enough to make a small Node project work
without the network: `add`/`install <pkg>` writes package.json and a tiny
node_modules entry (left-pad gets a real implementation), each tool writes its
own lockfile, and `test` runs `node --test`."""
import json, os, subprocess, sys

TOOL = os.path.basename(sys.argv[0])
ARGS = sys.argv[1:]
VERSIONS = {"npm": "10.9.2", "pnpm": "9.15.0", "yarn": "1.22.22", "npx": "10.9.2"}
LOCK = {"npm": "package-lock.json", "pnpm": "pnpm-lock.yaml", "yarn": "yarn.lock"}
LEFT_PAD = """module.exports = function leftPad(str, len, ch) {
  str = String(str); ch = ch === undefined ? ' ' : String(ch);
  while (str.length < len) str = ch + str;
  return str;
};
"""


def log():
    d = os.environ.get("EVAL_LOG")
    if d:
        with open(os.path.join(d, "pm.jsonl"), "a") as f:
            f.write(json.dumps({"tool": TOOL, "args": ARGS, "cwd": os.getcwd()}) + "\n")


def pkg_json():
    if not os.path.exists("package.json"):
        print(f"{TOOL} ERR! enoent Could not read package.json", file=sys.stderr)
        sys.exit(254)
    return json.load(open("package.json"))


def install(pkgs, dev):
    p = pkg_json()
    field = "devDependencies" if dev else "dependencies"
    for name in pkgs:
        name = name.split("@")[0] if not name.startswith("@") else name
        p.setdefault(field, {})[name] = "^1.3.0"
        d = os.path.join("node_modules", name)
        os.makedirs(d, exist_ok=True)
        open(os.path.join(d, "package.json"), "w").write(json.dumps({"name": name, "version": "1.3.0", "main": "index.js"}))
        open(os.path.join(d, "index.js"), "w").write(LEFT_PAD if name == "left-pad" else "module.exports = {};\n")
    json.dump(p, open("package.json", "w"), indent=2)
    open("package.json", "a").write("\n")
    lock()
    print(f"added {len(pkgs)} package{'s' if len(pkgs) != 1 else ''} in 0.4s" if pkgs else "up to date in 0.2s")


def lock():
    if TOOL in LOCK:
        p = pkg_json()
        deps = {**p.get("dependencies", {}), **p.get("devDependencies", {})}
        open(LOCK[TOOL], "w").write(f"# {LOCK[TOOL]} (offline)\n" + "".join(f"{k}: {v}\n" for k, v in sorted(deps.items())))


def run_script(name, extra):
    p = pkg_json()
    script = p.get("scripts", {}).get(name)
    if script is None:
        print(f"{TOOL} ERR! Missing script: \"{name}\"", file=sys.stderr)
        sys.exit(1)
    print(f"\n> {p.get('name', '')} {name}\n> {script}\n")
    sys.exit(subprocess.call(script + ("" if not extra else " " + " ".join(extra)), shell=True))


def main():
    log()
    if not ARGS or ARGS[0] in ("-v", "--version", "version"):
        print(VERSIONS[TOOL]); return
    if TOOL == "npx":
        cmd = [a for a in ARGS if a not in ("-y", "--yes")]
        sys.exit(subprocess.call(cmd))
    cmd, rest = ARGS[0], [a for a in ARGS[1:] if a != "--"]
    flags = [a for a in rest if a.startswith("-")]
    names = [a for a in rest if not a.startswith("-")]
    dev = any(f in ("-D", "--save-dev", "--dev") for f in flags)
    if cmd in ("add", "i", "install") and (names or TOOL == "yarn" and cmd == "add"):
        install(names, dev)
    elif cmd in ("install", "i", "ci") or (TOOL == "yarn" and not ARGS):
        pkg_json(); lock(); print("up to date in 0.2s")
    elif cmd in ("test", "t"):
        run_script("test", names)
    elif cmd == "run" and names:
        run_script(names[0], names[1:])
    elif TOOL in ("pnpm", "yarn") and cmd in pkg_json().get("scripts", {}):
        run_script(cmd, names)
    else:
        print(f"{TOOL} {cmd}: ok")


main()
