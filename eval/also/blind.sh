#!/bin/bash
# The blind run, once: OLD=binary NEW=binary HOME_=DIR THEIRS=DIR eval/also/blind.sh SET.json FILL.jsonl WORK MAX_USD
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); w=$3; mkdir -p "$w"
python3 "$here/../ask2/mix.py" "$1" "$2" 0 "$w/plain.json"
python3 "$here/../ask2/mix.py" "$1" "$2" 1000 "$w/large.json"
c() { [ -f "$w/$2" ] || python3 "$here/calls.py" "$w/$1.json" "$w/$2" --work "$w" --max-usd "$usd" "${@:3}"; }
usd=$4
for s in plain large; do  # started again after a failure, it writes no call twice
  c $s $s.old.json --tool hippo --bin "$OLD" --home "$HOME_"
  c $s $s.new.json --tool hippo --bin "$NEW" --home "$HOME_"
  c $s $s.theirs.json --tool theirs --home "$THEIRS"
done
c large sonnet.old.json --tool hippo --bin "$OLD" --home "$HOME_" --model sonnet --only answerable
c large sonnet.new.json --tool hippo --bin "$NEW" --home "$HOME_" --model sonnet --only answerable
stores=()
for s in plain large; do stores+=(--store "$s=$w/$s.old.json,$w/$s.new.json,$w/$s.theirs.json"); done
python3 "$here/study.py" read "$1" "$2" --work "$w" --saved "${SAVED:-$(date -u +%F)}" --reps 3 --max-usd "$usd" "${stores[@]}"
python3 "$here/study.py" hand --work "$w"
