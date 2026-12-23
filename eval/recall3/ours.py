"""eval/ask2/ours.py for a build with a sentence encoder: the same calls, except that before the questions it waits until the
server has the encoder's vectors, as in a session that has run for a few seconds. A build without the encoder is not waited for.

    python3 eval/recall3/ours.py DATA.json OUT.json --hippo BIN --home DIR [--stores DIR] [--fill global] [--env NAME=VALUE]
"""
import pathlib
import sqlite3
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent / "ask2"))
import ours  # noqa: E402

LACKING = "SELECT count(*) FROM memories WHERE superseded_by IS NULL AND enc IS NULL AND coalesce(key, '') NOT LIKE 'playbook.%'"


def wait(db):
    t = time.time()
    while True:
        c = sqlite3.connect(db, timeout=10)
        try:
            n = c.execute(LACKING).fetchone()[0]
        except sqlite3.OperationalError:  # no such column: an older hippo
            return
        finally:
            c.close()
        if not n:
            time.sleep(1)
            return
        if time.time() - t > 120:
            sys.exit(f"{n} memories of {db} still have no vector")
        time.sleep(0.2)


class Server(ours.Server):
    def __init__(self, hippo, home, db, ns, extra=()):
        super().__init__(hippo, home, db, ns, extra)
        self.db, self.off = db, any(e.startswith(("HIPPO_NO_ENCODER", "HIPPO_STRICT")) for e in extra)

    def call(self, name, **args):
        r = super().call(name, **args)
        if name == "recall" and args.get("query") == "warm up" and not self.off:
            wait(self.db)
            super().call("recall", query="warm up again")
        return r


ours.Server = Server
if __name__ == "__main__":
    ours.main()
