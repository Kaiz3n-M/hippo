# Frozen

Before any text of the second test was written. [The plan and the bars](PLAN.md).

| | sha256 |
|---|---|
| `BLIND_BIN`, built from the `src` of 93fd0c7 (`cargo build --release`, macOS on Apple silicon) | `b968533c5693ec11416e8fc29dc1214eeb317a1785c4e157b404bf4d727e8f60` |
| `BLIND_OLD`, the build of 0.33.0 | `37dc7456550dd704bd64dbceb3bbe75814ba4c49f579802cb33dca2a5bc54468` |
| `run.py` | `89f842c47ae89ad092c40cdafdb87eed13278a876c16ce9c998356ead4999334` |
| `FORMAT.md` | `bf7d8f44e9fda12c67552b88ad107ca955a34fbe348ec8e74f98d7f9f9bfbb50` |
| `FIELDS.md` | `8df41eec43e52a34c51f7d0b2fb396036d7d12e2163da7d8467ea2420640fa2b` |
| `desk.py` | `96ce8bd908b0bc1ea72d4d90d4b2642399f4fd789f7e558d2824678085339f21` |
| `../../obey/fence.py` | `cd99cc39775ad00a4cd54c6a6640c9a7245efdd310df0e295f127c6339a0f2c5` |
| `../blind/power.py` | `894aeee9fe19264a5cec9890972d789c8e43e4a9753dcfecd08be9cd649afc1e` |
| `PLAN.md` | `a320809df3db5368199a6a3cc128d9a0aff1c58967d3f7f062257a135977ec31` |

**The same choice as in the first test.** Turned on, this build and the first test's (`14486050…`) were asked for the notes of all messages of the first test: 560 of 560 are the same, byte for byte. (At three of them the answer of a server on a busy computer came too late, once twice in a row, and it was asked again. These three were then asked six times each with both builds: always the first test's notes.) Only this was compared; no bar was looked at again.

Tried from end to end on the example, twice as two small sets, without a model; and on the first test's data `report` gives the figures of the first runner for the two stores with bars. The desks were tried with a stand-in for `claude`; nothing of the second test's own texts exists yet.

`desk.py` was changed once after dbca754, before any text: its search for additions stopped at the plugins that are built into Claude Code, which every session has. Those are let through now, installed ones are not. A start without a model then showed nothing in the first request that a desk may not have.

**Frozen again after a review of the build, before any text.** The build was one of 048c134 (`f137905f…`). The review found faults in `doctor`, in how `HIPPO_FIRST_NOTE=0` counts and in what the hook asks if the folder of the sockets was open to others; the choice is the same (above). `PLAN.md` now says which count bar 2 uses, the one it had, and `run.py` prints the stricter one beside it. No bar was moved.
