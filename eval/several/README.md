# Questions that need several memories

"Who should review the change to the service Petra owns?", "what did we change about deploys this autumn?", "is the new price lower than
the one before the summer?" Our other sets have one expected memory a question, and could not see how `recall` does here.

**This is a development set.** The change below was chosen on it, so its gain here is an upper guess, not a blind result.

## The set

[dev.json](dev.json): 200 memories (three projects and one person's private life, 50 each) and 120 questions: 48 chains, 36 collections,
36 comparisons. 89 need two memories, 28 three, 3 four. Sonnet 5.6 wrote it ([write.py](write.py)), not Haiku, because it had to keep 50
connected notes consistent; the brief says nothing of any memory tool. All of it was read by the model that built the change; nine
questions were reworded or had their needed memories corrected. Two stores a project: these memories alone, and with 900 unrelated ones of
[`fillG.jsonl`](../whose/fillG.jsonl) before them. The brief asks for notes that connect by names, which suits a change that follows names.

Measures, fixed before the first run: does one reply hold **all** needed memories; does Haiku 5.5 answer right after that reply; and when it
may call `recall` up to three times more. Haiku writes the call from the tool's definition ([calls.json](calls.json), the same for every
build) and Sonnet 5.5 grades against the reference answer. One reading a question, no labels by hand.

## What was there, and what was tried (2026-12-23)

| all needed memories in one reply, of 120 | alone | with 900 more | tokens a reply |
|---|---:|---:|---:|
| mcp-memory-service 13.6.0, as Haiku calls it | 77 | 50 | 701, 693 |
| hippo 0.15.0 | 97 | 79 | 273, 325 |
| **following names, room made (this change)** | **108** (+15 -4, p = 0.02) | **93** (+16 -2, p = 0.001) | 271, 319 |

By kind, with 900 more, before and after: chains 26 and 34 of 48, collections 21 and 24 of 36, comparisons 32 and 35 of 36.

| right answers by Haiku, with 900 more, of 120 | one recall | up to three more calls |
|---|---:|---:|
| mcp-memory-service 13.6.0 | 48 | not run |
| hippo 0.15.0 | 76 | 74 (it made no further call) |
| 0.15.0 with the sentence in the definition | | 84 |
| **this change with the sentence** | 85 (+12 -3, p = 0.04) | **96** (+24 -2, p < 0.001; 0.12 further calls a question) |

The sentence: "When the answer hangs on a person or thing that one of them names, or a part of it is missing, call again with that name or
part before you answer." About 35 tokens.

**The parts.** Replayed from stored scores, with every reply as long as it was (alone, with 900 more; 0.15.0: 97, 79): following names
only behind what matched (weight 0.03) 104, 92; room only (three matches, then the encoders' order) 97, 82; both 106, 95. Similarity to the first three
memories in place of names: 101, 91, and more single memories lost. A longer reply also helps, and costs: 700 tokens in place of 350 gave
109, 96.

**The weight of a shared name.** 0.04 found as many here, but in set H lost what it gained; from 0.01 to 0.025 nothing was lost there.
0.025 was taken: so sets G and H had a part in the choice too.

## Questions with one memory

Sets G and H with 1,000 more, the calls of their own runs, the expected memory in the reply:

| | 0.15.0 | this change | |
|---|---:|---:|---|
| G, 320 answerable | 293 | 299 | +6 -0, p = 0.03 |
| H, 320 answerable | 279 | 284 | +5 -0, p = 0.06 |

Set H read by Haiku with up to three more calls, only the 481 questions where something else was shown: right on 172, then 181 of 208
answerable ones (+12 -3); wrong on 0, then **4** of 273 that nothing stored answers (p = 0.13). None of the four followed a further call;
one is a sum done wrong and one holds the same facts as before without its caveat. It is still the number to watch in a blind test. Further
calls: 47 on 450 unanswerable questions.

## Not shown

A blind result; agents other than Haiku; time (the machine was overloaded: no timing here means anything); personal questions asked inside
a project, where at most three personal memories are shown; dates of saving, as all were saved on one day; LongMemEval and LoCoMo; stores
far above 1,000, where a project's names pass the limit of 15 memories; notes in languages that do not capitalise names, or that
capitalise all nouns.

    python3 eval/ask2/mix.py eval/several/dev.json eval/whose/fillG.jsonl 900 large.json
    python3 eval/several/several.py stores large.json STORES --bin BIN --home HOME
    python3 eval/several/several.py replay large.json eval/several/calls.json out.json --stores STORES --bin BIN --home HOME
    python3 eval/several/several.py read large.json out.json --work DIR --again 3 --stores STORES --bin BIN --home HOME
    python3 eval/several/several.py judge large.json out.again3.json --work DIR
