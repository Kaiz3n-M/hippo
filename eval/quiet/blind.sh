#!/bin/bash
# The blind run, once:  BASE=binary NEW=binary HOME_=DIR eval/quiet/blind.sh SET.json FILL.jsonl WORK MAX_USD
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); w=$3; mkdir -p "$w"
python3 "$here/../ask2/mix.py" "$1" "$2" 0 "$w/plain.json"; python3 "$here/../ask2/mix.py" "$1" "$2" 1000 "$w/large.json"
for s in plain large; do for b in base new; do
  bin=$BASE; [ $b = new ] && bin=$NEW
  [ -f "$w/$s.$b.json" ] || python3 "$here/../recall3/ours.py" "$w/$s.json" "$w/$s.$b.json" --hippo "$bin" --home "$HOME_"
done; done
python3 "$here/study.py" read "$1" "$2" --work "$w" --saved "${SAVED:-$(date -u +%F)}" --max-usd "$4" --store "plain=$w/plain.base.json,$w/plain.new.json" --store "large=$w/large.base.json,$w/large.new.json"
python3 "$here/study.py" hand --work "$w"
