# The blind test of BLIND.md, from the material to the verdict.   blind.sh material | run
# Set before: CAP2 (an empty work folder) and the other variables of capture2/llm.py, CLAUDE_CONFIG_DIR, W (this checkout), OLD_BIN, NEW_BIN, LIVE (a folder for the sessions, not under .claude).
# Every step goes on where it stopped. Nothing here looks at a result before the verdict.
set -u
export MAX_SESSIONS=${MAX_SESSIONS:-100}
M=$CAP2/material.json
if [ "$1" = material ]; then
  [ -e "$M" ] || python3 $W/eval/light/gen.py $M 10 0 || exit 1
  shasum -a 256 $M
  exit
fi
python3 $W/eval/light/live.py $M $LIVE --ask on=$OLD_BIN,capture files=$NEW_BIN,capture off=$OLD_BIN || exit 1
READINGS=2 python3 $W/eval/light/judge.py $M $LIVE $CAP2/results.json on files off || exit 1
python3 $W/eval/light/verdict.py $CAP2/results.json on files off | tee $CAP2/verdict.txt
echo BLIND DONE
