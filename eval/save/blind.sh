# The blind test, from the material to the verdict.   blind.sh material | run
# Set before: S1 (an empty work folder with bin, clock and models), CODE, SAVE, PY, FILLER, RULES, LIVE, MAX_SESSIONS; OLD_BIN, NEW_BIN; MEM0 (a command that starts run_arms.py with Mem0's Python); LOCK (the build lock).
# Every step goes on where it stopped. Nothing here looks at a result.
set -u
cd "$S1"
r() { for i in 1 2 3 4 5 6 7 8; do "$@" && return; echo "again: $*"; sleep 60; done; echo "GAVE UP: $*"; exit 1; }
G="$PY $SAVE/gen.py" R="$PY $SAVE/run_arms.py"
if [ "$1" = material ]; then
  [ -e material/projects.json ] || r $G seeds 6
  for p in $($PY -c "import json; print(*json.load(open('material/projects.json')))"); do
    n=$((${n:-0} + 1)); [ $n -le 3 ] && t=b || t=a
    [ -e material/$p-$t.ok ] || { r $G $t $p; r $G check-$t $p; touch material/$p-$t.ok; }
  done
  [ -e material/live.json ] || r $PY $SAVE/live_gen.py material/live.json 16 8
  shasum -a 256 material/projects.json material/live.json $(ls material/*.ok | sed 's/\.ok/.json/')
  echo MATERIAL DONE; exit
fi
set -- $($PY -c "import json; print(*json.load(open('material/projects.json')))")
C="$1 $2 $3" N="$4 $5 $6" F=$1
export MORE_ARMS="hippo-19=$OLD_BIN hippo-new=$NEW_BIN hippo-19f2000=$OLD_BIN hippo-newf2000=$NEW_BIN"
for p in $C; do for a in hippo-19 hippo-new; do r $R save $a $p b; done; r $MEM0 save mem0-haiku $p b; done
for p in $N; do for a in hippo-19 hippo-new; do r $R save $a $p a; done; done
ARMS=hippo-19,hippo-new,mem0-haiku r $MEM0 ask b $C
ARMS=hippo-19,hippo-new r $R ask a $N
[ -e results/fuller.txt ] || { r $PY $SAVE/fuller.py $F b 2000 hippo-19 hippo-new > results/fuller.part; mv results/fuller.part results/fuller.txt; }
ARMS=hippo-19f2000,hippo-newf2000 r $R ask b $F
r $R judge b $C; r $R judge a $N
for p in $C; do EVERY=2 r $PY $SAVE/noise.py $p b hippo-19 hippo-new; r $PY $SAVE/outdated.py $p hippo-19 hippo-new; done
echo CLOSED DONE
[ -e results/live-run.json ] || JOBS=2 r $PY $SAVE/live.py material/live.json results/live-run.json $LIVE old=$OLD_BIN new=$NEW_BIN
[ -e results/live.json ] || r $PY $SAVE/live_judge.py material/live.json results/live-run.json results/live.json
[ -e results/speed.json ] || r lockf -k $LOCK $PY $SAVE/speed.py $OLD_BIN $NEW_BIN 500 results/speed.json
c() { echo "$*" | tr ' ' ,; }
$PY $SAVE/verdict.py hippo-19 hippo-new mem0-haiku C=$(c $C) N=$(c $N) L=results/live.json O=old,new F=$F:2000 S=results/speed.json | tee results/verdict.txt
echo BLIND DONE
