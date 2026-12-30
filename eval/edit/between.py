"""What can happen between an edit and its question, with the build and its models: `between.py BIN`. Needs $HIPPO_MODELS. Prints a line for each case and fails if one is wrong."""
import json
import os
import re
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
from blind import ready  # noqa: E402
from read import Server, store  # noqa: E402

FILE = "# Shop\n\n## Baking\n\nThe baker comes at 03:30 on weekdays.\nThe rye loaf costs 4.20.\n\n## Doors\n\nDoors open at 07:00 on weekdays.\n"
A, B, C = "The baker comes at 03:30 on weekdays.", "The baker comes at 03:00 on weekdays.", "The baker comes at 02:15 on weekdays."
NOTES = ["The baker starts at half past three on weekdays.", "Cardamom buns have no nuts in them.", "The van is parked behind the mill.", "Paula does the books on Fridays.",
         "Flour comes from the mill in Harrow.", "The till is counted at closing time.", "Aprons are washed on Mondays.", "The oven man is called Tomasz."]


class Shop:
    def __init__(self, binary, at):
        self.binary, self.home, self.db, self.root, self.n = binary, f"{at}/home", f"{at}/m.db", os.path.realpath(at) + "/in", 0
        os.makedirs(self.root)
        subprocess.run(["git", "init", "-q", self.root], check=True)
        store(binary, self.home, self.db, [(t, 1_700_000_000 + i) for i, t in enumerate(NOTES)], self.root)
        self.s = Server(binary, self.home, self.db, self.root).ready()

    def write(self, text, path="docs/shop.md"):
        p = f"{self.root}/{path}"
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, "w", encoding="utf-8") as f:
            f.write(text)

    def new(self):
        """A session that has not started, and the file as it was."""
        self.n += 1
        self.write(FILE)
        return f"s{self.n}"

    def look(self, session, tool, **input_):
        said = self.s.call("look", event="PostToolUse", tool=tool, session=session, error="", agent="", input=json.dumps(input_))
        return json.loads(said).get("hookSpecificOutput", {}).get("additionalContext", "")

    def edit(self, session, old, new, path="docs/shop.md", wait=True):
        p = f"{self.root}/{path}"
        text = open(p, encoding="utf-8").read()
        assert old in text, (old, text)
        self.write(text.replace(old, new, 1), path)
        said = self.look(session, "Edit", file_path=p, old_string=old, new_string=new)
        if wait:
            ready(self.s)
        return said

    def next(self, session):
        return self.look(session, "Bash", command="ls")

    def hook(self, what, session, **more):
        env = {"PATH": "/usr/bin:/bin", "HOME": self.home, "HIPPO_HOME": self.home, "HIPPO_DB": self.db, "HF_HUB_OFFLINE": "1"}
        o = subprocess.run([self.binary, "hook", what, "--namespace", "proj"], input=json.dumps({"session_id": session, "cwd": self.root, **more}), capture_output=True, text=True, env=env, cwd=self.root)
        return o.stdout

    def cli(self, *a):
        env = {"PATH": "/usr/bin:/bin", "HOME": self.home, "HIPPO_HOME": self.home, "HIPPO_DB": self.db, "HF_HUB_OFFLINE": "1"}
        o = subprocess.run([self.binary, *a, "--namespace", "proj"], capture_output=True, text=True, env=env, cwd=self.root)
        assert o.returncode == 0, o.stderr
        return o.stdout


wrong = 0


def case(name, said, want):
    global wrong
    asked = re.findall(r"^#(\d+) ", said, re.M) if "You changed" in said else []
    ok = asked == ([str(want)] if want else [])
    wrong += not ok
    print("ok   " if ok else "WRONG", name, "" if ok else repr(said))


with tempfile.TemporaryDirectory() as t:
    x = Shop(os.path.abspath(sys.argv[1]), t)
    s = x.new()
    case("the hook of the edit itself asks nothing", x.edit(s, A, B), None)
    case("the next call asks", x.next(s), 1)
    case("once", x.next(s) + x.hook("stop", s), None)
    s = x.new()
    x.edit(s, A, B)
    case("the end of a reply asks", json.loads(x.hook("stop", s)).get("reason", ""), 1)
    s = x.new()
    x.edit(s, A, B)
    case("not while a stop hook keeps it going", x.hook("stop", s, stop_hook_active=True), None)
    s = x.new()
    x.edit(s, A, B, wait=False)
    first = x.next(s)
    ready(x.s)
    case("a call that comes at once, or the one after it", first + x.next(s), 1)
    s = x.new()
    x.edit(s, A, B, wait=False)
    x.edit(s, B, A)
    case("undone at once", x.next(s) + x.next(s), None)
    s = x.new()
    x.edit(s, A, B)
    x.write(FILE)
    case("undone by a command", x.next(s), None)
    s = x.new()
    x.edit(s, A, B, wait=False)
    q = x.edit(s, B, C)
    case("changed twice: asked about what stands now", q + x.next(s), 1)
    s, other = x.new(), "other-session"
    x.edit(s, A, B)
    case("another session is not asked", x.next(other) + x.hook("stop", other), None)
    case("this one is", x.next(s), 1)
    s = x.new()
    x.edit(s, A, B)
    x.hook("prompt", s, prompt="hippo-mem pause")
    case("paused after the edit", x.next(s) + x.hook("stop", s), None)
    x.edit(s, B, C)
    x.hook("prompt", s, prompt="hippo-mem resume")
    case("asked when saving goes on", x.next(s), 1)
    s = x.new()
    x.hook("prompt", s, prompt="hippo-mem pause")
    x.edit(s, A, B)
    x.hook("prompt", s, prompt="hippo-mem resume")
    case("an edit made while paused", x.next(s) + x.hook("stop", s), None)
    s = x.new()
    x.write(".env*\nlocal/\n", ".gitignore")
    x.write(FILE, "local/shop.md")
    x.edit(s, A, B, "local/shop.md")
    case("a file that git leaves out", x.next(s), None)
    x.cli("never", "bakery")
    x.write(FILE, "docs/bakery.md")
    x.edit(s, A, B, "docs/bakery.md")
    case("a path with a word that is never to be saved", x.next(s), None)
    s = x.new()
    x.edit(s, A, B)
    x.s.end()
    case("the server has ended: the end of the reply still asks", json.loads(x.hook("stop", s)).get("reason", ""), 1)
    x.s = Server(x.binary, x.home, x.db, x.root).ready()
    s = x.new()
    x.edit(s, A, B, wait=False)
    x.s.end()
    time.sleep(0.5)
    print("note  the server ended in the middle of a search:", "asked at the end" if "You changed" in x.hook("stop", s) else "not asked, nothing broken")
    x.s = Server(x.binary, x.home, x.db, x.root).ready()
    s = x.new()
    x.edit(s, A, B)
    x.s.call("remember", text="The baker starts at three on weekdays.", replaces=1)
    case("the note was replaced", x.next(s) + x.hook("stop", s), None)
    x.s.end()
print("wrong:", wrong)
sys.exit(bool(wrong))
