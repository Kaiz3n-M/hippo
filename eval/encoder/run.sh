#!/bin/bash
# The whole study: WORK=<scratch folder> LOCOMO=<locomo.json> HIPPO=<binary built from f1e6fed> bash eval/encoder/run.sh
# WORK/hippo/models holds hippo's two models, WORK/m/<owner>__<name>/ each encoder as its publisher ships it
# (config.json, tokenizer.json, model.safetensors, 2_Dense/), WORK/m/potion a copy of potion-base-8M.
# Python with torch, transformers, tokenizers, safetensors, numpy, onnxruntime. Four threads.
set -e
H=$(cd "$(dirname "$0")" && pwd); R=$H/../..; mkdir -p $WORK/{home,claude,d,out/stores,vec}; cd $H
cp $R/eval/closest/blind.json $WORK/d/A.json; cp $R/eval/ask/setB.json $WORK/d/B.json; python3 chat.py
for s in A B; do for n in 1000 5000; do
  python3 $R/eval/ask2/mix.py $WORK/d/$s.json $R/eval/ask/fill.jsonl $n $WORK/d/$s$n.json
  python3 $R/eval/ask2/mix.py $WORK/d/$s.json $WORK/d/chat.jsonl $n $WORK/d/${s}chat$n.json
done; done
python3 mk.py
N="A B Aother Bother A1000 B1000 A5000 B5000 Achat1000 Bchat1000 Achat5000 Bchat5000"
for n in $N; do for m in full strict; do
  python3 $R/eval/ask2/ours.py $WORK/d/$n.json $WORK/out/$n.$m.json --hippo $HIPPO --home $WORK --stores $WORK/out/stores/$n $([ $m = strict ] && echo --env HIPPO_STRICT=1)
done; done
B() { env -i PATH=/usr/bin:/bin HOME=$WORK/home HIPPO_HOME=$WORK/hippo CLAUDE_CONFIG_DIR=$WORK/claude HIPPO_DB=$WORK/bench.db RAYON_NUM_THREADS=4 VECLIB_MAXIMUM_THREADS=4 "$@" > /dev/null; }
for n in $N; do B HIPPO_RERANK_TOP=60 HIPPO_BENCH_CANDS=$WORK/out/$n.cands.jsonl $HIPPO bench $WORK/d/$n.bench.json; done
for h in 0 1; do for p in hint lhint; do B HIPPO_NO_RERANK=1 HIPPO_BENCH_CANDS=$WORK/out/$p$h.jsonl $HIPPO bench $WORK/d/$p$h.json; done; done
B HIPPO_RERANK_TOP=60 HIPPO_BENCH_CANDS=$WORK/out/loco.cands.jsonl $HIPPO bench $LOCOMO
B $HIPPO bench --dump $WORK/out/loco.dump.jsonl $LOCOMO
python3 mk.py hints; python3 store.py; python3 embed.py; python3 rr.py small 1000 5000 other; python3 grid.py small 1000 5000 other; python3 cv.py
python3 more.py small:inv 1000:inv 5000:inv 1000:usr 5000:usr chat1000:r chat5000:r chat1000:usr chat5000:usr small:r 1000:r 5000:r other:inv
python3 loco.py
