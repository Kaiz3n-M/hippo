"""Machines that share a folder, for run.py: each a scratch HOME, HIPPO_HOME
and its own copy of the folder. The files are opened with OpenSSL, not with
hippo's code."""

import ctypes
import json
import os
import shutil
import sqlite3
import subprocess
import threading
from pathlib import Path

MAGIC = b"hippo sync 1\n"
LIBCRYPTO = os.environ.get("LIBCRYPTO", "/opt/homebrew/opt/openssl@3/lib/libcrypto.dylib")
# slow.c, built.
SLOW = os.environ.get("SLOW_LIB", "")
_c = ctypes.CDLL(LIBCRYPTO)
for f in ("EVP_CIPHER_CTX_new", "EVP_aes_256_gcm"):
    getattr(_c, f).restype = ctypes.c_void_p


def gcm(key, nonce, data, tag=None):
    """Decrypts when given a tag (None if it does not match), else encrypts."""
    enc = tag is None
    ctx = ctypes.c_void_p(_c.EVP_CIPHER_CTX_new())
    out = ctypes.create_string_buffer(len(data) + 16)
    n = ctypes.c_int()
    try:
        _c.EVP_CipherInit_ex(ctx, ctypes.c_void_p(_c.EVP_aes_256_gcm()), None, key, nonce, int(enc))
        _c.EVP_CipherUpdate(ctx, None, ctypes.byref(n), MAGIC, len(MAGIC))
        _c.EVP_CipherUpdate(ctx, out, ctypes.byref(n), data, len(data))
        got = n.value
        if not enc:
            _c.EVP_CIPHER_CTX_ctrl(ctx, 0x11, 16, tag)
        if _c.EVP_CipherFinal_ex(ctx, ctypes.byref(out, got), ctypes.byref(n)) != 1:
            return None
        if enc:
            t = ctypes.create_string_buffer(16)
            _c.EVP_CIPHER_CTX_ctrl(ctx, 0x10, 16, t)
            return out.raw[:got] + t.raw
        return out.raw[:got]
    finally:
        _c.EVP_CIPHER_CTX_free(ctx)


def raw_key(shown):
    return bytes.fromhex(shown.strip().removeprefix("hippo-sync-"))


def unseal(key, blob):
    if not blob.startswith(MAGIC) or len(blob) < len(MAGIC) + 28:
        return None
    b = blob[len(MAGIC):]
    plain = gcm(key, b[:12], b[12:-16], b[-16:])
    return None if plain is None else plain.decode()


def seal(key, text):
    nonce = os.urandom(12)
    return MAGIC + nonce + gcm(key, nonce, text.encode())


class Failed(Exception):
    pass


class Machine:
    def __init__(self, root, name, exe):
        self.name, self.exe = name, exe
        self.root = Path(root) / name
        self.home, self.hippo = self.root / "home", self.root / "hippo"
        self.folder, self.repo = self.root / "drive", self.root / "shop"
        for d in (self.home, self.folder, self.repo / ".git"):
            d.mkdir(parents=True)
        (self.repo / ".git/HEAD").write_text("ref: refs/heads/main\n")
        (self.repo / ".git/config").write_text("")
        self.files = self.folder / "hippo-memory"
        self.db = self.hippo / "memory.db"

    def env(self, **more):
        e = {"PATH": "/usr/bin:/bin", "HOME": self.home, "HIPPO_HOME": self.hippo, "HIPPO_NO_MODEL": "1",
             "CLAUDE_CONFIG_DIR": self.home / "claude", **more}
        return {k: str(v) for k, v in e.items()}

    def run(self, *args, exe=None, stdin="", ok=True, cwd=None, **env):
        p = subprocess.run([exe or self.exe, *map(str, args)], input=stdin, capture_output=True, text=True,
                           env=self.env(**env), cwd=cwd or self.root, timeout=60)
        if "panicked" in p.stderr or (ok and p.returncode != 0):
            raise Failed(f"{self.name}: {args}: {p.returncode}\n{p.stdout}\n{p.stderr}")
        return p.stdout + ("" if ok else p.stderr)

    def lose(self, r):
        """Rows are gone as after damage and a repair: no statement deleted them, so no trigger ran. Returns how
        many memories."""
        c = sqlite3.connect(self.db, timeout=20)
        c.isolation_level = None
        c.execute("BEGIN IMMEDIATE")
        q = "SELECT name, sql FROM sqlite_master WHERE type = 'trigger' AND tbl_name = 'memories'"
        triggers = c.execute(q).fetchall()
        for n, _ in triggers:
            c.execute(f"DROP TRIGGER {n}")
        part = r.choice([0.2, 0.5, 1])
        had = c.execute("SELECT count(*) FROM memories").fetchone()[0]
        for t, w in (("memories", "namespace = 'global' AND expires_at IS NULL"), ("sync_state", "1")):
            if t == "memories" or r.random() < 0.5:
                for (i,) in c.execute(f"SELECT id FROM {t} WHERE {w} ORDER BY id").fetchall():
                    if r.random() < part:
                        c.execute(f"DELETE FROM {t} WHERE id = ?", (i,))
        if r.random() < 0.3:
            c.execute("DELETE FROM sqlite_sequence")  # ids are given out again
        for _, q in triggers:
            c.execute(q)
        c.execute("COMMIT")
        left = c.execute("SELECT count(*) FROM memories").fetchone()[0]
        c.close()
        return had - left

    def sql(self, q, *args, write=False):
        c = sqlite3.connect(self.db, timeout=20)
        try:
            v = c.execute(q, args).fetchall()
            if write:
                c.commit()
            return v
        finally:
            c.close()

    def rows(self):
        """Permanent global memories: id, key, text, superseded_by."""
        return self.sql("SELECT id, key, text, superseded_by FROM memories WHERE namespace='global' "
                        "AND expires_at IS NULL")

    def shown(self):
        """Those live: key, text, tags, date, cues."""
        return sorted((k or "", t, ",".join(sorted(g.split(","))), a, c or "") for k, t, g, a, c in self.sql(
            "SELECT key, text, tags, created_at, cues FROM memories WHERE namespace='global' AND expires_at IS NULL "
            "AND superseded_by IS NULL"))

    def config(self, k):
        r = self.sql("SELECT v FROM sync_config WHERE k=?", k)
        return r[0][0] if r else None

    def own(self):
        return self.files / f"{self.config('machine')}.hippo"

    def turn_on(self, key=None):
        if key is None:
            self.run("sync", "on", self.folder, "--yes")
            return raw_key(self.run("sync", "key"))
        self.run("sync", "on", self.folder, "--yes", "--key", HIPPO_SYNC_KEY="hippo-sync-" + key.hex())
        return key


def entries(key, blob):
    plain = unseal(key, blob)
    return None if plain is None else [json.loads(l) for l in plain.splitlines()[1:]]


def fresh(path):
    shutil.rmtree(path, ignore_errors=True)
    Path(path).mkdir(parents=True)
    return Path(path)


def rpc(p, i, method, params):
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}) + "\n")
    p.stdin.flush()
    while True:
        line = p.stdout.readline()
        if not line:
            raise RuntimeError("server ended")
        v = json.loads(line)
        if v.get("id") == i:
            return v


class Server:
    def __init__(self, m, exe=None):
        self.p = subprocess.Popen([exe or m.exe, "serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.PIPE, text=True, env=m.env(), cwd=m.repo)
        self.err = []
        threading.Thread(target=lambda: self.err.extend(self.p.stderr), daemon=True).start()
        self.i = 0
        self.call_raw("initialize", {"protocolVersion": "2025-03-26", "capabilities": {},
                                     "clientInfo": {"name": "t", "version": "1"}})
        self.p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n')
        self.p.stdin.flush()

    def call_raw(self, method, params):
        self.i += 1
        return rpc(self.p, self.i, method, params)

    def tool(self, name, **a):
        v = self.call_raw("tools/call", {"name": name, "arguments": a})
        assert "error" not in v and not v["result"].get("isError"), v
        return v["result"]["content"][0]["text"]

    def stop(self):
        self.p.stdin.close()
        self.p.wait(10)
        assert not [e for e in self.err if "panicked" in e or "rror" in e], self.err
