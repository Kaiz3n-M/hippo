#!/bin/bash
# The blind run, once: a set by someone else, on its own and with 1,000 unrelated memories mixed in.
#   OLD=0.12.0-binary NEW=frozen-binary THEIRS=DIR (see theirs.py) SCRATCH=DIR (home, hippo/models, claude) \
#   SAVED=$(date -u +%F) eval/ask/blind.sh SET.json WORK MAX_USD
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); set_=$1; w=$2; mkdir -p "$w"
python3 "$here/../closest/blind.py" prep "$set_" "$w/plain.json"
python3 "$here/mix.py" "$w/plain.json" 1000 "$w/large.json"
for s in plain large; do
  for v in old new; do
    bin=$OLD; [ $v = new ] && bin=$NEW
    HOME=$SCRATCH/home HIPPO_HOME=$SCRATCH/hippo CLAUDE_CONFIG_DIR=$SCRATCH/claude RAYON_NUM_THREADS=4 VECLIB_MAXIMUM_THREADS=4 \
      nice "$bin" bench "$w/$s.json" --dump "$w/$s.$v.jsonl" | tail -1
  done
done
nice python3 "$here/../closest/mms.py" "$w/plain.json" "$w/plain.theirs.json" --home "$THEIRS"
nice python3 "$here/theirs.py" "$w/large.json" "$w/large.theirs.json" --home "$THEIRS"
python3 "$here/study.py" read "$set_" --work "$w" --saved "$SAVED" --cheap --max-usd "$3" \
  --store plain="$w/plain.old.jsonl,$w/plain.new.jsonl,$w/plain.theirs.json,3" \
  --store 1000="$w/large.old.jsonl,$w/large.new.jsonl,$w/large.theirs.json,3"
python3 "$here/study.py" hand --work "$w"
