# Development

[Back to the README](../README.md)

```sh
cargo test                                        # unit tests + an MCP stdio round trip (offline)
cargo run --release -- bench                      # our dataset with the shipped defaults
cargo run --release -- bench --sweep --failures   # retune on dev, report test, list every miss
python3 eval/build_dataset.py                     # regenerate the dataset (asserts its own rules)
```

LongMemEval and LoCoMo: see `eval/longmemeval/README.md` and
`eval/locomo/README.md`. Changes per release: [CHANGELOG.md](../CHANGELOG.md).

**Roadmap:** recall on every prompt in Cursor and Copilot CLI, once their
prompt hooks can add context.

## Contributing

Issues and pull requests are welcome. If you change ranking or abstention, run
`cargo run --release -- bench --sweep` before and after, and include both
results in the PR. Report the held-out (test) numbers, not the dev ones.
