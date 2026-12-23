#!/bin/bash
# The blind run, once: eval/ask2/blind.sh without its side run (the key before the text), with this study's ours.py and theirs.py and a report of its own.
#   OLD=0.12.0-binary NEW=frozen-binary OURS=DIR (home, hippo/models) THEIRS=DIR (.venv, home) \
#   eval/recall3/blind.sh SET.json FILL.jsonl WORK MAX_USD [REPS]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); ask2=$here/../ask2; set_=$1; fill=$2; w=$3; usd=$4; reps=${5:-3}; mkdir -p "$w"
saved=${SAVED:-$(date -u +%F)}
python3 "$ask2/mix.py" "$set_" "$fill" 0 "$w/plain.json"
python3 "$ask2/mix.py" "$set_" "$fill" 1000 "$w/large.json"
for s in plain large; do  # started again after a failure, it asks no server twice
  [ -f "$w/$s.old.json" ] || python3 "$here/ours.py" "$w/$s.json" "$w/$s.old.json" --hippo "$OLD" --home "$OURS"
  [ -f "$w/$s.new.json" ] || python3 "$here/ours.py" "$w/$s.json" "$w/$s.new.json" --hippo "$NEW" --home "$OURS"
  [ -f "$w/$s.theirs.json" ] || python3 "$here/theirs.py" "$w/$s.json" "$w/$s.theirs.json" --home "$THEIRS"
done
stores=()
for s in plain large; do stores+=(--store "$s=$w/$s.old.json,$w/$s.new.json,$w/$s.theirs.json"); done
python3 "$ask2/study.py" read "$set_" "$fill" --work "$w" --saved "$saved" --reps "$reps" --max-usd "$usd" "${stores[@]}"
python3 "$ask2/study.py" hand --work "$w"
