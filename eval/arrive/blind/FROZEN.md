# What is frozen

31 December 2026, before any session of an arm. After this, plan, bars, form and material are not changed.

| file | sha256 |
|---|---|
| [PLAN.md](PLAN.md) | `ede6468734d88ab8ea04be39bd4aba15f47c602b4e775b3bf78883cbb9119e0e` |
| [FORMAT.md](FORMAT.md) | `b141999fa1b53cc275796192b9aef6a9e99e8b67bcba26f31d0d9fd1e0fddcf7` |
| [FIELDS.md](FIELDS.md) | `42d281a21c866c38d988f396847e2be7cfd8097a857a3ac20e2733f821e2b2cc` |
| [form.py](form.py) | `eaa64c3856f2381a84d1563dc9773ddf83ef1eb3c69fe46d4640e57b0eeb3801` |
| [desk.py](desk.py) | `bc776cb96a01ef2cf0aee4ec4bae280e2ad2d44565449f2c99e431fef91de09b` |
| [mix.py](mix.py) | `5a36f1b1d84e7cecb32deb968df8f0485b7c1f6d79a5c61709999696e910b535` |
| [power.py](power.py) | `a42f05d30c53c57b95b214c8ba2e00480743720bf8e301d1073ee655c0053895` |
| [power.txt](power.txt) | `c48bd08e4987980e646d3f370a197a1b7beebd5b9bf5065de15de3a4ffc9b456` |
| [material.sha256](material.sha256) | `7aa6c86c0439f9bd8b1bb4f181bb48f669df059e4a01a565f653a2f9e6c498c3` |

PLAN.md was added to on 31 December, before any session of an arm (its sum before: `8f66f78e3bfd49f1...`): the six
tasks the blind solver does not pass `works` on, 88 tasks that count after the marks, the near-miss baseline, how
capture, marks, stores and runner work, and at most 4 sessions at once. Later the same day, still before any arm: the
near-miss sessions are dropped and bar 4 can't be judged, decided from the baseline alone; 266 sessions; a stop at
80% of the week splits no pair. No bar changed in its number.

`material.sha256` lists every file of the 19 projects. To check them, in the folder that holds them: `shasum -a 256 -c material.sha256`.

## The build: OPEN

**Not frozen. Its line is filled in before the first measured session.** Both arms use one build; the new one has
`HIPPO_WIDE_RECALL=on` in the environment of the MCP server.

| build | sha256 |
|---|---|
| | |

## Not yet made

Checksums are added here before the first measured session: the marks and the captured notes, the mixed stores, the
20 near misses chosen by the baseline, the runner. None of them changes a text above.
