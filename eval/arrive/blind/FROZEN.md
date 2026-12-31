# What is frozen

31 December 2026, before any session of an arm. After this, plan, bars, form and material are not changed.

| file | sha256 |
|---|---|
| [PLAN.md](PLAN.md) | `9e7d1de3a7dccbe41a00e0fa53d7ef32df94126d744612d314d19f9ba80fb82d` |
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
80% of the week splits no pair. No bar changed in its number. Then the build's line and the status were written in.

`material.sha256` lists every file of the 19 projects. To check them, in the folder that holds them: `shasum -a 256 -c material.sha256`.

## The build

Frozen on 31 December, before any session of an arm on the 19. Both arms use this one file; the new one has
`HIPPO_WIDE_RECALL=on` in the environment of the MCP server, and nothing else differs.

| build | sha256 |
|---|---|
| `hippo-wide-blind`, from commit 39c3f53 (hippo-mem 0.35.0) | `9b3b8f083ad64665f3aae877f9860ca8b1ce94fe1c24902c70c3221e2ef305d4` |

The test suite on 39c3f53: 991 passed, 1 failed. The cause is two tests of `tests/whole.rs` that shared a folder, no
fault of the program.

## The runner and what was made from the material

| file | sha256 |
|---|---|
| [run.py](run.py) | `53406b9ad3783e9aad1d52e00059ea92be718a14e04aae6d73d8c1232215ff90` |
| [common.py](common.py) | `beb0b1fdcf5f5e13cc6aa064bc65c5430a21e9459e504edb2c1ec4fe31158d68` |
| [stores.py](stores.py) | `10a30c4dcb1d189b17656a14112d33a38c8932bdf1f77a2d8810164f54aaccf9` |
| [marks.py](marks.py) | `f084a9d8adc52247cb457a8cdb9e692757442ef4bd44832ff1307c6639b5484e` |
| [MARKS.md](MARKS.md) | `3044dc7d8efa7b5fc97e66915ffad41e5398654366b138ba3ab1cc813f948e00` |
| [arms.json](arms.json) | `afb86a98008844ff08eac55ee34d6d4fe7813869b31d01c818ac04a94b431d44` |
| [works-no.json](works-no.json) | `fd692aecbe0aa4910f50c486446a43496212b6f3d3e6562c8e51492a63c58024` |
| [../../models/run.py](../../models/run.py) | `e3fa3e47177bf5fa65f64a1e765b99ef38e900f01bbaa5288c78f9100642a24f` |
| [../../obey/fence.py](../../obey/fence.py) | `cd99cc39775ad00a4cd54c6a6640c9a7245efdd310df0e295f127c6339a0f2c5` |
| [data.sha256](data.sha256) | `5384c9d6a362ad1ea623dc76fff1032edf78b9d407767c76471fef6d7508f11a` |

`data.sha256` lists the captured notes, the marks, the mixed stores, the near-miss baseline and its choice; to check
them, in the folder that holds them: `shasum -a 256 -c data.sha256`.
