# LoCoMo

[LoCoMo](https://github.com/snap-research/locomo) (Maharana et al., "Evaluating
Very Long-Term Conversational Memory of LLM Agents", ACL 2024): 10 conversations
between two people, 19 to 32 sessions and about 590 turns each, with 1,986
questions annotated with the turns that hold their evidence.

```sh
curl -fsSLO https://raw.githubusercontent.com/snap-research/locomo/main/data/locomo10.json
python3 eval/locomo/convert.py locomo10.json locomo.json            # adversarial = abstention
python3 eval/locomo/convert.py --paper locomo10.json locomo_paper.json  # adversarial scored like the rest
cargo run --release -- bench locomo.json
```

- Every turn is a memory, `Speaker: text`, with the photo caption appended when
  the turn shares an image. Each conversation is its own namespace.
- Categories as in the LoCoMo repo's data: 1 multi-hop, 2 temporal,
  3 open-domain, 4 single-hop, 5 adversarial. By default adversarial questions
  expect no answer (kind `unknown`); `--paper` scores them against their
  evidence turns, as the paper's Table 3 does.
- 4 open-domain questions cite evidence ids that don't exist in the
  conversation and are dropped, leaving 1,982.
- `bench` prints a per-kind table with `any@k` (some evidence turn in the top
  k), `all@10` and `frac@k` (share of a question's evidence turns in the top
  k). The paper's Table 3 doesn't say which reading its R@k uses.

Results (v0.3.0, Apple M-series CPU): see the README's Benchmark section.
