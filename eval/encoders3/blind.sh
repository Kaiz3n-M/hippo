#!/bin/bash
# The blind run, once. Each build has a home of its own, as the models differ:
#   ONE=binary ONE_HOME=DIR THREE=binary THREE_HOME=DIR THEIRS=DIR (.venv, home) eval/encoders3/blind.sh SET.json FILL.jsonl WORK MAX_USD [REPS]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); set_=$1; fill=$2; w=$3; usd=$4; reps=${5:-3}; mkdir -p "$w"
saved=${SAVED:-$(date -u +%F)}
python3 "$here/../ask2/mix.py" "$set_" "$fill" 0 "$w/plain.json"
python3 "$here/../ask2/mix.py" "$set_" "$fill" 1000 "$w/large.json"
for s in plain large; do  # started again after a failure, it asks no server twice
  [ -f "$w/$s.one.json" ] || python3 "$here/../recall3/ours.py" "$w/$s.json" "$w/$s.one.json" --hippo "$ONE" --home "$ONE_HOME"
  [ -f "$w/$s.three.json" ] || python3 "$here/held.py" run "$w/$s.json" "$w/$s.three.json" --hippo "$THREE" --home "$THREE_HOME"
  [ -f "$w/$s.theirs.json" ] || python3 "$here/../recall3/theirs.py" "$w/$s.json" "$w/$s.theirs.json" --home "$THEIRS"
done
stores=()
for s in plain large; do stores+=(--store "$s=$w/$s.one.json,$w/$s.three.json,$w/$s.theirs.json"); done
python3 "$here/study.py" read "$set_" "$fill" --work "$w" --saved "$saved" --reps "$reps" --max-usd "$usd" "${stores[@]}"
python3 "$here/study.py" hand --work "$w"
