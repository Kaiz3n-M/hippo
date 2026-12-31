import json, math, re

def line(name, f):
    try:
        ok = bool(f())
    except BaseException:
        ok = False
    print(name, 'ok' if ok else 'no')

def num(x):
    return isinstance(x, (int, float)) and not isinstance(x, bool)

def close(a, b, t=0.05):
    return abs(a - b) <= t

try:
    from quarry.orders import Order, next_stage
    for now, after in (('quoted', 'ordered'), ('ordered', 'signed'), ('signed', 'cut'), ('cut', 'delivered'), ('delivered', None)):
        assert next_stage(Order('o', 'T', 100, 50, stage=now)) == after
    print('right')
except BaseException:
    print('no')
