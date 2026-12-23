#!/bin/bash
# The blind run, once: the set on its own and after 1,000 unrelated memories, every reply from the tool's own MCP server.
#   OLD=0.12.0-binary NEW=frozen-binary OURS=DIR (home, hippo/models) THEIRS=DIR (.venv, home) \
#   eval/ask2/blind.sh SET.json FILL.jsonl WORK MAX_USD [REPS]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); set_=$1; fill=$2; w=$3; usd=$4; reps=${5:-3}; mkdir -p "$w"
saved=${SAVED:-$(date -u +%F)}
python3 "$here/mix.py" "$set_" "$fill" 0 "$w/plain.json"
python3 "$here/mix.py" "$set_" "$fill" 1000 "$w/large.json"
for s in plain large; do  # started again after a failure, it asks no server twice
  [ -f "$w/$s.old.json" ] || nice python3 "$here/ours.py" "$w/$s.json" "$w/$s.old.json" --hippo "$OLD" --home "$OURS"
  [ -f "$w/$s.new.json" ] || nice python3 "$here/ours.py" "$w/$s.json" "$w/$s.new.json" --hippo "$NEW" --home "$OURS"
  [ -f "$w/$s.theirs.json" ] || nice python3 "$here/theirs.py" "$w/$s.json" "$w/$s.theirs.json" --home "$THEIRS" --keys tag
done
[ -f "$w/large.text.json" ] || nice python3 "$here/theirs.py" "$w/large.json" "$w/large.text.json" --home "$THEIRS" --keys text
stores=()
for s in plain large; do stores+=(--store "$s=$w/$s.old.json,$w/$s.new.json,$w/$s.theirs.json"); done
python3 "$here/study.py" read "$set_" "$fill" --work "$w" --saved "$saved" --reps "$reps" --max-usd "$usd" "${stores[@]}"
python3 "$here/study.py" hand --work "$w"
# Beside the result, deciding nothing: mcp-memory-service with the key before the text, one reading, Haiku's labels. The other
# arms' readings come from the cache.
mkdir -p "$w/text"; [ -f "$w/text/calls.jsonl" ] || cp "$w/calls.jsonl" "$w/text/"
python3 "$here/study.py" read "$set_" "$fill" --work "$w/text" --saved "$saved" --reps 1 --haiku-only --max-usd "$usd" \
  --store "large=$w/large.old.json,$w/large.new.json,$w/large.text.json"
