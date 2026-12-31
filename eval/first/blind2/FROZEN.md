# Frozen

Before any text of the second test was written. [The plan and the bars](PLAN.md).

| | sha256 |
|---|---|
| `BLIND_BIN`, built from the `src` of 048c134 (`cargo build --release`, macOS on Apple silicon) | `f137905f76accdc35882fe135f9ab32706cb0e96cf73fcbf88b809b81423ad1e` |
| `BLIND_OLD`, the build of 0.33.0 | `37dc7456550dd704bd64dbceb3bbe75814ba4c49f579802cb33dca2a5bc54468` |
| `run.py` | `c50f7907288235a5a8418463b4535a95949e623c8426718f0d57be102282d8e6` |
| `FORMAT.md` | `bf7d8f44e9fda12c67552b88ad107ca955a34fbe348ec8e74f98d7f9f9bfbb50` |
| `FIELDS.md` | `8df41eec43e52a34c51f7d0b2fb396036d7d12e2163da7d8467ea2420640fa2b` |
| `desk.py` | `96ce8bd908b0bc1ea72d4d90d4b2642399f4fd789f7e558d2824678085339f21` |
| `../../obey/fence.py` | `cd99cc39775ad00a4cd54c6a6640c9a7245efdd310df0e295f127c6339a0f2c5` |
| `../blind/power.py` | `894aeee9fe19264a5cec9890972d789c8e43e4a9753dcfecd08be9cd649afc1e` |
| `PLAN.md` | `0c78fdbc2f40d8ded95a77c440c8bfe6ab6eef6ee5981e0873ae3e80263acd10` |

**The same choice as in the first test.** Turned on, this build and the first test's (`14486050…`) were asked for the notes of all messages of the first test: 560 of 560 are the same, byte for byte. (At two cases a message came too late to a busy server and was asked again.) Only this was compared; no bar was looked at again.

Tried from end to end on the example, twice as two small sets, without a model; and on the first test's data `report` gives the figures of the first runner for the two stores with bars. The desks were tried with a stand-in for `claude`; nothing of the second test's own texts exists yet.

`desk.py` was changed once after dbca754, before any text: its search for additions stopped at the plugins that are built into Claude Code, which every session has. Those are let through now, installed ones are not. A start without a model then showed nothing in the first request that a desk may not have.
