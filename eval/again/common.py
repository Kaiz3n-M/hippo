"""Shared: a scratch environment for hippo-mem and the material."""
import glob, json, os, re, subprocess

HIPPO = os.environ["AGAIN_BIN"]          # a copy of the release binary
WORK = os.environ["AGAIN_WORK"]          # a scratch folder
MODELS = os.environ["AGAIN_MODELS"]      # the models folder
REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SHAPED = re.compile(r"(?i)^(no[, ]|nope|actually|not quite|don'?t |stop |never |always )")
FILTER = re.compile(r"(?i)\b(no|nope|don'?t|do not|never|always|stop|not|instead|we use|use|keep|only|again|actually|please)\b")


def candidate(t):
    return len(t) <= 300 and not t.rstrip().endswith("?") and bool(FILTER.search(t))


def env(name):
    home = os.path.join(WORK, name)
    e = {k: v for k, v in os.environ.items() if not k.startswith(("HIPPO_", "CLAUDE"))}
    e.update(HOME=home, USERPROFILE=home, HIPPO_HOME=home + "/hippo", XDG_CONFIG_HOME=home + "/xdg",
             CLAUDE_CONFIG_DIR=home + "/claude")
    os.makedirs(home + "/hippo", exist_ok=True)
    os.makedirs(home + "/proj/.git", exist_ok=True)
    if not os.path.exists(home + "/hippo/models"):
        os.symlink(MODELS, home + "/hippo/models")
    return e, home + "/proj"


def run(e, cwd, *args, stdin=None):
    r = subprocess.run([HIPPO, *args], env=e, cwd=cwd, input=stdin, capture_output=True, text=True, check=True)
    return r.stdout


def projects():
    """[(project, [[user message, ...] per conversation])], the written conversations of eval/unseen."""
    out = []
    for f in sorted(glob.glob(REPO + "/eval/unseen/blind/*/*/conversations.json")):
        convs = [[m["text"] for m in c["messages"] if m["role"] == "user"] for c in json.load(open(f))]
        out.append((f.split("/")[-2], convs))
    return out
