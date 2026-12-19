"""Keep every Nth item of a huge top-level JSON array read from stdin.

LongMemEval_M is 2.7 GB; this samples it while downloading, without storing it:

    curl -sL https://huggingface.co/datasets/xiaowu0162/longmemeval-cleaned/resolve/main/longmemeval_m_cleaned.json \
        | python3 sample_stream.py 5 data/m_every5.json
"""
import sys, json
n = 10**9; every = int(sys.argv[1]); out = open(sys.argv[2], "w"); seen = 0
depth = 0; in_str = esc = False; buf = []; items = 0; started = False
out.write("[")
while items < n:
    chunk = sys.stdin.read(1 << 20)
    if not chunk: break
    for ch in chunk:
        if not started:
            if ch == "[": started = True
            continue
        if depth == 0 and not in_str and ch in ", \n\r\t]":
            continue
        buf.append(ch)
        if in_str:
            if esc: esc = False
            elif ch == "\\": esc = True
            elif ch == '"': in_str = False
            continue
        if ch == '"': in_str = True
        elif ch in "{[": depth += 1
        elif ch in "}]":
            depth -= 1
            if depth == 0:
                obj = "".join(buf); buf = []
                json.loads(obj)  # validate
                seen += 1
                if (seen - 1) % every == 0:
                    out.write(("," if items else "") + obj); items += 1
                if items >= n: break
out.write("]"); out.close()
print("items", items, file=sys.stderr)
