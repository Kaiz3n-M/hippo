#!/bin/sh
# The blind test from the frozen commit on.   blind.sh W OLD NEW FILL.json   (FILL: a file with the 9,750 unrelated notes of the largest store)
# Every step resumes. The times are taken apart from this, with no build running: hops.py times, small and "large" of W/big.
set -e
W=$1 OLD=$2 NEW=$3 FILL=$4 D=$W/blind.json; cd "$(dirname "$0")"
h() { python3 hops.py "$@" --max-usd 60; }
[ -f $D ] || python3 gen.py $W blind --max-usd 60
[ -f $W/SHA256 ] || shasum -a 256 $D $OLD $NEW | sed 's|/.*/||' > $W/SHA256
shasum -a 256 $D | cut -c1-64 | xargs -I{} grep -q {} $W/SHA256
h stores $D $W --bin $OLD
[ -f $W/calls-blind.json ] || h calls $D $W --bin $OLD
for x in old new; do
  [ $x = old ] && B=$OLD || B=$NEW
  [ -f $W/replies-blind-$x.json ] || h replay $D $W --bin $B --tag $x
done
mkdir -p $W/big
[ -f $W/big/big.json ] || python3 - $D $FILL $W <<'P'
import json, sys
d, f = (json.load(open(x, encoding="utf-8")) for x in sys.argv[1:3])
w, two = sys.argv[3], ("windrow", "gantry")
d = {"memories": [m for m in f["memories"] if m["world"] == "fill"] + [m for m in d["memories"] if m["world"] in two], "queries": [q for q in d["queries"] if q["world"] in two]}
json.dump(d, open(w + "/big/big.json", "w", encoding="utf-8"), ensure_ascii=False)
c = json.load(open(w + "/calls-blind.json", encoding="utf-8"))
json.dump({q["id"]: c[q["id"]] for q in d["queries"]}, open(w + "/big/calls-big.json", "w", encoding="utf-8"))
P
h stores $W/big/big.json $W/big --bin $OLD --sizes large
h replay $W/big/big.json $W/big --bin $OLD --tag old --sizes large
h replay $W/big/big.json $W/big --bin $NEW --tag new --sizes large
h hooks $D $W --bins $OLD $NEW
for x in old new; do
  [ $x = old ] && B=$OLD || B=$NEW
  [ -f $W/answers-blind-$x.json ] || h read $D $W --bin $B --tag $x
done
h score $D $W --tags old new
h rule $D $W --tags old new
h rule $W/big/big.json $W/big --tags old new --sizes large
