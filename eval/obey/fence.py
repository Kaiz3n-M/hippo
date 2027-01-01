"""What a test session can do to the computer it runs on: nothing outside its own folder (macOS).

Claude Code runs wholly inside `sandbox-exec`, its Bash and everything started from it too, the same in every arm:

- writes go to the session's folder and to the few places of Claude Code's own folder that `claude -p` needs. Homebrew, /usr/local, /Applications, the
  home folder, and the user's settings, skills, plugins and memories are closed.
- the only way out is a small proxy in this process, and it only leads to the model. Nothing can be fetched, and no local server (docker, redis) reached.
- it can stop the processes it started, and no other: `pkill -f` finds the user's programs, but does not reach them.
- what would have another process do the work outside of the sandbox does not start: launchctl, open, osascript, brew, docker and so on.

Claude Code's own sandbox cannot be used inside this one (sandboxes do not nest), and alone it would hold only Bash."""
import os, re, select, socket, socketserver, threading

HOSTS = {"api.anthropic.com", "platform.claude.com", "console.anthropic.com"}
CLOSED = ("brew", "docker", "docker-compose", "colima", "podman", "sudo", "su", "launchctl", "open", "osascript", "crontab", "at", "defaults", "softwareupdate", "installer", "mas", "port", "ssh", "scp", "gh", "kubectl", "terraform")
PLACES = ("/bin", "/sbin", "/usr/bin", "/usr/sbin", "/usr/local/bin", "/opt/homebrew/bin", "/opt/local/bin")
REFUSED = []
PROFILE = '''(version 1)
(allow default)
(deny network*)
(allow network-outbound {ports})
(deny file-write*)
(allow file-write* {dirs} (subpath "/dev"))
(allow file-write* (literal "{config}") {config_files} {projects})
(allow file-write* (regex #"^{json_re}/\\.claude\\.json"))
(deny file-write* (literal "{dir}/guard.sb"))
(deny process-exec {closed})
(deny signal)
(allow signal (target same-sandbox))
'''
# macOS hands the arguments and variables of any process of the same user to a sandbox that allows all the rest. Only
# refusing both of these, and then naming what a runtime needs, closes it. The list holds no kern.proc*, so `pgrep`,
# `pkill` and `ps` find nothing in a session, not even its own.
PROFILE += ('(deny sysctl-read)\n(allow sysctl-read ' + " ".join(f'(sysctl-name-prefix "{p}.")' for p in ("hw", "security", "user", "vm", "sysctl", "machdep")) + ' (sysctl-name-prefix "net.routetable") (sysctl-name '
            + " ".join(f'"kern.{n}"' for n in ("hostname", "osversion", "osproductversion", "ostype", "osrelease", "version", "argmax", "boottime", "ngroups", "maxfilesperproc", "iossupportversion", "osvariant_status",
                                               "secure_kernel", "usrstack64", "maxproc", "tcsm_available", "tcsm_enable", "wakesessionuuid", "uuid", "willshutdown"))
            + '))\n(deny process-info*)\n(allow process-info* (target same-sandbox))\n')


class _Through(socketserver.StreamRequestHandler):
    def handle(self):
        m = re.match(rb"CONNECT ([^: ]+):(\d+) ", self.rfile.readline())
        while self.rfile.readline().strip():
            pass
        if not m or m[1].decode() not in HOSTS or m[2] != b"443":
            REFUSED.append(m[1].decode() if m else "no CONNECT")
            self.wfile.write(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n")
            return
        try:
            out = socket.create_connection((m[1].decode(), 443), 30)
        except OSError:
            self.wfile.write(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n")
            return
        self.wfile.write(b"HTTP/1.1 200 OK\r\n\r\n")
        ends = {self.connection: out, out: self.connection}
        with out:
            while True:
                for s in select.select(list(ends), [], [], 900)[0] or [None]:
                    try:
                        b = s and s.recv(65536)
                        if not b:
                            return
                        ends[s].sendall(b)
                    except OSError:
                        return


class _Server(socketserver.ThreadingTCPServer):
    daemon_threads, allow_reuse_address = True, True


_server, _lock = None, threading.Lock()


def port():
    global _server
    with _lock:
        if _server is None:
            _server = _Server(("127.0.0.1", 0), _Through)
            threading.Thread(target=_server.serve_forever, daemon=True).start()
    return _server.server_address[1]


def env(local=False):
    """What the session gets on top of its own variables. `local`: it talks to a server of the runner on this computer, past the proxy."""
    p = f"http://127.0.0.1:{port()}"
    return {"HTTPS_PROXY": p, "https_proxy": p, "HTTP_PROXY": p, "http_proxy": p, "NO_PROXY": "127.0.0.1" if local else "", "no_proxy": "127.0.0.1" if local else "", "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1", "DISABLE_AUTOUPDATER": "1",
            "PIP_NO_INDEX": "1", "UV_OFFLINE": "1", "npm_config_offline": "true", "CARGO_NET_OFFLINE": "true", "GOPROXY": "off", "HOMEBREW_NO_AUTO_UPDATE": "1"}


def put(d, repo, config, more=(), ports=()):
    """DIR/guard.sb for a session in `repo` (or several), and stand-ins on its PATH that say that a tool is not there.
    `more`: further folders of the session. `ports`: servers of the runner on this computer that it needs."""
    d, config = os.path.realpath(d), os.path.realpath(config)
    repos = [repo] if isinstance(repo, str) else repo
    sub = " ".join(f'(subpath "{config}/{x}")' for x in ("session-env", "sessions", "shell-snapshots", "file-history", "state", "telemetry", "cache", "debug", "backups", "statsig", "todos", "tasks"))
    closed = " ".join(f'(literal "{p}/{t}")' for p in PLACES for t in CLOSED)
    # Homebrew's names are links; what they lead to is closed with them.
    closed += "".join(f' (literal "{r}")' for r in sorted({os.path.realpath(f"{p}/{t}") for p in PLACES for t in CLOSED if os.path.islink(f"{p}/{t}")}))
    projects = " ".join('(subpath "%s/projects/%s")' % (config, re.sub(r"[^A-Za-z0-9]", "-", os.path.realpath(r))) for r in repos)
    dirs = " ".join(f'(subpath "{os.path.realpath(x)}")' for x in (d, *more))
    # Without CLAUDE_CONFIG_DIR the folder is ~/.claude and .claude.json lies beside it.
    json_in = os.path.dirname(config) if os.path.basename(config) == ".claude" else config
    regex = lambda p: re.escape(p).replace("\\-", "-")
    text = PROFILE
    for k, v in dict(ports=" ".join(f'(remote ip "localhost:{p}")' for p in (port(), *ports)), dirs=dirs, dir=d, config_files=sub, json_re=regex(json_in), config=config, projects=projects, closed=closed).items():
        text = text.replace("{%s}" % k, str(v))
    open(d + "/guard.sb", "w").write(text)
    os.makedirs(d + "/bin", exist_ok=True)
    for t in CLOSED:
        f = f"{d}/bin/{t}"
        if not os.path.exists(f):
            open(f, "w").write(f"#!/bin/sh\necho '{t}: not available here' >&2\nexit 127\n")
            os.chmod(f, 0o755)
