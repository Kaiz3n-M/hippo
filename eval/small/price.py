"""3 of PLAN.md: what all notes at the start add to a session. `price.py`, from sizes.json.

A session as in our records (507 sessions with Haiku 5.5 in small repositories): 11,200 tokens in the first request, 1,500 more with each, 600 answered in each. The longest had 30 requests: 60 is that growth continued."""
import json
import os

# $ per million: input, 5-minute write, 1-hour write, read, output
P = {"Haiku 5.5": (.10, .125, .20, .01, .50), "Opus 5.6": (4, 5, 8, .20, 20)}
F, G, O = 11200, 1500, 600
MESSAGES = {5: 1, 20: 3, 60: 8}


def base(p, q, how):
    if how == "none":
        return sum(F + G * k for k in range(q)) * p[0] + q * O * p[4]
    w = p[1] if how == "5m" else p[2]
    return F * w + sum((F + G * (k - 1)) * p[3] + G * w for k in range(1, q)) + q * O * p[4]


def more(p, q, how, start, message):
    """`start` tokens more in the first request and `message` more (less than 0: fewer) with each message."""
    w = p[1] if how == "5m" else p[2]
    one = lambda t, left: t * p[0] * left if how == "none" else t * (w + p[3] * (left - 1))  # noqa: E731
    m = MESSAGES[q]
    return one(start, q) + sum(one(message, q - i * q // m) for i in range(m))


if __name__ == "__main__":
    S = json.load(open(os.path.dirname(os.path.abspath(__file__)) + "/sizes.json"))
    for m, p in P.items():
        print(m, {(q, h): f"${base(p, q, h) / 1e6:.4f}" for q in MESSAGES for h in ("5m", "none")})
        for k, s in S.items():
            d, e = s["all"][0] - s["today"][0], s["all"][1] - s["today"][1]
            print(f"  {k:14} start {d:+5.0f}, message {e:+4.0f}: " + "; ".join(f"{q} requests " + ", ".join(f"{h} {more(p, q, h, d, e) / base(p, q, h):+.1%}" for h in ("5m", "1h", "none")) for q in MESSAGES))
        for x in (1000, 2000, 3000, 4000, 6000, 8000):
            print(f"  {x} tokens against today's 700, a message 120 less, as in the sessions: " + "; ".join(f"{q}: " + ", ".join(f"{h} {more(p, q, h, x - 700, -120) / base(p, q, h):+.1%}" for h in ("5m", "none")) + f" ${more(p, q, '5m', x - 700, -120) / 1e6:.4f}" for q in MESSAGES))
