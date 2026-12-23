"""Fine-tune the cross-encoder on groups, keeping the original's scores on
general pairs. usage: train.py BASE DATA OUT --seed N [options]"""
import argparse, json, math, random, time, pathlib
import numpy as np, torch, torch.nn.functional as F
import model as M

a = argparse.ArgumentParser()
a.add_argument("base"); a.add_argument("data"); a.add_argument("out")
a.add_argument("--seed", type=int, default=1); a.add_argument("--steps", type=int, default=6000)
a.add_argument("--lr", type=float, default=2e-5); a.add_argument("--groups", type=int, default=12)
a.add_argument("--keep", type=float, default=0.05, help="weight of the squared distance to the original's scores")
a.add_argument("--pairs", type=int, default=32); a.add_argument("--rank", type=float, default=0.5)
a.add_argument("--bias", type=float, default=0.0, help="logit that means 50%%")
a.add_argument("--soft", type=float, default=0.0, help="weight of a teacher's scores (field `t`)")
a.add_argument("--drop", default="", help="comma-separated sources to leave out")
a.add_argument("--temp", type=float, default=2.0, help="logits per nat of the decision loss")
a.add_argument("--save-every", type=int, default=0)
o = a.parse_args()
random.seed(o.seed); np.random.seed(o.seed); torch.manual_seed(o.seed)
m, tok = M.load(o.base); m.to(M.DEV)
gs = [json.loads(l) for l in open(f"{o.data}/groups.jsonl")]
gs = [g for g in gs if g["src"] not in o.drop.split(",")]
keep = [tuple(json.loads(l)) for l in open(f"{o.data}/keep.jsonl")]
cache = pathlib.Path(o.data) / "keep_scores.npy"
if not cache.exists(): np.save(cache, M.score(m, tok, keep))
kt = np.load(cache); assert len(kt) == len(keep)
kenc = M.encode(tok, keep)
if o.soft:  # teacher.py label; its scores brought to hippo's scale (tuned on the development sets)
    t, i = np.load(f"{o.data}/teacher.npy") * 0.75 - 6.68, 0
    for g in gs: g["t"] = t[i:i + len(g["docs"])].tolist(); i += len(g["docs"])
    assert i == len(t)
for g in gs: g["enc"] = M.encode(tok, [(g["q"], d) for d in g["docs"]])
print(len(gs), "groups", len(keep), "pairs", flush=True)
nod = ("bias", "LayerNorm.weight")
opt = torch.optim.AdamW([dict(params=[p for n, p in m.named_parameters() if not n.endswith(nod)], weight_decay=0.01),
                         dict(params=[p for n, p in m.named_parameters() if n.endswith(nod)], weight_decay=0.0)], lr=o.lr)
warm = o.steps // 10
sched = torch.optim.lr_scheduler.LambdaLR(opt, lambda s: min((s + 1) / warm, max(0.0, (o.steps - s) / (o.steps - warm))))
order, korder, t0, log = [], [], time.time(), []
m.train()
for step in range(1, o.steps + 1):
    if len(order) < o.groups: order = random.sample(range(len(gs)), len(gs))
    if not korder:  # batches of like length: padding would double the work
        kk = random.sample(range(len(keep)), 40 * o.pairs)
        kk.sort(key=lambda i: len(kenc[i][0]))
        korder = [kk[i:i + o.pairs] for i in range(0, len(kk), o.pairs)]; random.shuffle(korder)
    b = [gs[order.pop()] for _ in range(o.groups)]
    # A few batch shapes only (MPS compiles one graph per shape).
    n = [len(g["docs"]) for g in b]
    while sum(n) % 8: n[n.index(max(n))] -= 1
    b = [dict(g, enc=g["enc"][:k], labels=g["labels"][:k], fs=g.get("fs", [0.0] * k)[:k], t=g.get("t", [])[:k]) for g, k in zip(b, n)]
    enc = [e for g in b for e in g["enc"]]
    s = m(**M.batch(enc)).logits[:, 0]
    y = torch.tensor([float(v) for g in b for v in g["labels"]], device=M.DEV)
    # What hippo decides on: the score plus lambda (3) times the first stage's,
    # against the threshold (-5.6). Without first-stage scores, the score alone.
    fs = torch.tensor([v for g in b for v in g["fs"]], device=M.DEV)
    raw = s
    s = (s + 3.0 * fs + 5.6) / o.temp if "fs" in gs[0] else s - o.bias
    loss = F.binary_cross_entropy_with_logits(s, y)
    if o.rank:
        i, L = 0, []
        for g in b:
            k = len(g["enc"])
            if g["labels"][0] and k > 1: L.append(-F.log_softmax(s[i:i + k], 0)[0])
            i += k
        if L: loss = loss + o.rank * torch.stack(L).mean()
    if o.soft:
        t = torch.tensor([v for g in b for v in g["t"]], device=M.DEV)
        loss = loss + o.soft * F.mse_loss(raw, t)
    lk = torch.zeros((), device=M.DEV)
    if o.keep:
        ix = korder.pop()
        ks = m(**M.batch([kenc[i] for i in ix])).logits[:, 0]
        lk = F.mse_loss(ks, torch.tensor(kt[ix], device=M.DEV))
    (loss + o.keep * lk).backward()
    torch.nn.utils.clip_grad_norm_(m.parameters(), 1.0)
    opt.step(); sched.step(); opt.zero_grad(set_to_none=True)
    if step % 50 == 0: log.append((loss.item(), lk.item()))
    if step % 500 == 0:
        l = np.mean(log[-10:], 0); print(step, f"loss {l[0]:.3f} keep {l[1]:.3f} {time.time() - t0:.0f}s", flush=True)
    if o.save_every and step % o.save_every == 0 and step < o.steps: M.save(m, o.base, f"{o.out}-{step}")
M.save(m, o.base, o.out)
json.dump(vars(o), open(f"{o.out}/train_args.json", "w"))
