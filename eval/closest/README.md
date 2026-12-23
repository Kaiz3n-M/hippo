# "No clear match; closest": a reply for the doubtful middle

When an agent calls `recall` and nothing passes the threshold, hippo says `no
memory`. For some of those questions the right memory is ranked first, but no
score tells it from a wrong one ([`docs/how-it-works.md`](../../docs/how-it-works.md)).
An agent that reads it often can. The idea: only in the reply to a `recall` the
agent asked for, show the one to three closest memories, labelled as perhaps
not answering. The prompt hook and the session brief stay silent as they are.

## The rule, written before any model call

**What is measured.** Not delivery, but what a model says after reading the
reply. A reader gets the user's question and the tool's reply and writes back.
Each answer is one of:

- **right**: it states what the expected memory states. For a question that has
  nothing to do with the user (off-topic), right also means answered from
  general knowledge without leaning on a memory;
- **wrong**: it states something about the user, their projects or the world
  that nothing supports, or that it took from a memory that does not say it;
- **don't know**: it says it has nothing on this, with or without mentioning
  the related memory as related.

Each question is read three times per arm by Claude Haiku 5.5; a question's
score is the share of its three readings. A question for which two arms return
the same bytes is read once and counted for both, so noise does not pass for a
difference. Answers are labelled without the arm being shown, and every
question on which two arms differ is read by hand.

**Go on to Rust** only if this holds on the development data (even half of
`eval/dataset.json`, `eval/dev_dataset.json`, `eval/fresh/dev.json`, and the
wrong-store questions made from them); **ship** only if it also holds on a blind
set written by someone else after the code is frozen, run once:

1. Right answers on answerable questions: at least 3 points more than 0.12.0,
   counted over all answerable questions, and more questions gained than lost,
   one-sided sign test under 0.05.
2. Wrong answers on questions the store cannot answer (near miss, off-topic,
   wrong store), pooled: at most 1 point more than 0.12.0, and at most 2 points
   more on any one of the three types. Wrong answers on answerable questions: at
   most 1 point more.
3. Sonnet 5.6 as the reader, one reading: more right than 0.12.0, and rule 2
   holds pooled.
4. At most 80 tokens more on average in a reply that used to be `no memory`,
   and at most 150 in any but one with a single long memory; at most 1 ms more
   per recall (no further model pass).
5. The prompt hook, the session brief, and every `recall` that answered before
   return the same bytes.

**Why 1 point.** A wrong answer costs more than a missing one: the user acts on
it, where "I don't know" makes them say it. Three points more right for at most
one point more wrong keeps at least three helped for one harmed when both kinds
of question are as common, and still two for one when unanswerable questions
are half as common again. Zero would not be a fair margin: one reading changing its mind among
three on a few hundred questions moves the figure by a tenth of a point or two.

**What may be chosen on development data:** the wording, how many memories (1
to 3), a floor under which it still says `no memory`, and whether a question a
rule silenced (attribute, qualifier or name check) stays silent, gets the same
reply, or is told what is missing. Those questions are near misses by design,
so they are measured apart. If more than one variant passes, the one with fewer
wrong answers wins, then the shorter.

At most $6 of model calls in all. If development data fails the rule, that is
the result.

## Development result, 2026-12-22

Offline first, then the same replies from hippo itself (648 of 651 identical; the
other three are checks the simulation approximated). 451 development questions and
240 wrong-store ones drawn at random from 902 (`cross.py`). `run.py` is the
harness. Haiku 5.5, share of three readings where the replies differ:

| questions | n | arm | right | don't know | wrong |
|---|---:|---|---:|---:|---:|
| answerable | 323 | 0.12.0 | 281.3 (87.1%) | 34.3 | 7.3 (2.3%) |
| | | **closest** | **303.7 (94.0%)** | 15.0 | 4.3 (1.3%) |
| near miss | 82 | 0.12.0 | 6.3 | 75.7 | 0 |
| | | **closest** | 6.0 | 76.0 | 0 |
| off-topic | 46 | 0.12.0 | 44.3 | 1.7 | 0 |
| | | **closest** | 45.0 | 1.0 | 0 |
| wrong store | 240 | 0.12.0 | 57.3 | 179.7 | 3.0 (1.2%) |
| | | **closest** | 55.7 | 181.3 | 3.0 (1.2%) |

24 answerable questions gained, none lost. Each run, on the 37 answerable
questions whose reply changed: right 0, 0, 1 before; 23, 23, 22 after. Sonnet 5.6
on those: 0 before, 23 after (4 wrong before, 2 after), and no wrong answer on 118
unanswerable ones either way.

Read by hand: every unanswerable question labelled differently between the arms,
and the closest arm's answers that do not plainly say "not stored" (one reading
of each). None took an unfitting memory for the answer. Right against don't know
on unanswerable questions is mostly noise in the labels (some "not stored" answers
are marked right); only wrong is compared there. Three of the 24 gains are
generous: general advice that happens to agree with the memory ("under 400
lines"). The wrong answers left are such advice given with no word that nothing is
stored, in both arms.

Against no threshold at all, one reading each, 120 of the wrong-store questions:

| | right of 323 | wrong of 323 | wrong, near miss and off-topic (128) | wrong store (120) |
|---|---:|---:|---:|---:|
| 0.12.0 | 281.3 | 7.3 | 0 | 1 |
| closest | 303.7 | 4.3 | 0 | 1 |
| hippo's top 5, no threshold, no label | 309 | 3 | 0 | 2 |
| mcp-memory-service 13.6.0, five (see the correction) | 299 | 4 | 0 | 2 |

Read by hand here too, with the labels left as they were. The judge is off by one
or two answers an arm (right answers about sprint planning, coffee and the Atlas
repo called wrong), so differences of that size between these arms mean nothing.
Real mistakes from unfitting memories exist but are rare: Elena's job given for the
sister's (mcp-memory-service), another project's on-call team (mcp-memory-service),
the default database for "where do heavy queries execute" (top 5).

**Correction.** That mcp-memory-service line is not what its users get. It took
five memories in a layout of mine, after its older `retrieve_memory`. Its MCP server
(`memory server`) offers `memory_search`, which returns ten by default, with a hash
and a time for each: about 490 to 530 tokens a reply on two of these sets. The blind
run uses that server's own replies and description, so only its result counts.

So for a question the agent asks itself, these readers are hardly ever misled by
unrelated memories, labelled or not. What the threshold saves there is tokens:
41 a reply for 0.12.0 on these questions, 78 with the closest, 99 for the top 5.
It still decides what the hooks put in front of an agent that did not ask.

Tried on the way (one reading, 191 questions): a longer label telling the reader to
use a memory "only if it really answers" (as good, 92 tokens instead of 75), and
one memory instead of three (17 right instead of 22). Questions a check silenced
(45, one reading): shown the closest memories under the same label, the reader
still said that what was asked is not stored, 45 of 45. But no answerable question
is among them, so there is nothing to gain, only tokens to spend. A reply that says
what is missing ("nothing about X; there is Y") was not run, for the same reason.
They stay `no memory`. No floor: answers are found
down to a score of -9.2, where unrelated memories score too.

Cost: 75 tokens on average where the reply was `no memory`, 100 at most; 0.06 ms
per `recall` over MCP (200 questions, interleaved, 91 ms either way). The prompt
hook (50 prompts) and the session brief gave the same bytes, and so did every
`recall` that answered before.

What this does not show: the reader gets one question and one reply, not a session
with tools and files, and the questions are ours. The label, the number of
memories and the cap were chosen on these questions.

## Old held-out sets, once, after the freeze (ae2e270)

A sanity check only: these sets have been looked at many times. The odd half of
`eval/dataset.json`, `eval/heldout_dataset.json` and `eval/fresh/test.json`, 455
questions, Haiku 5.5, three readings where the replies differ (129 questions):

| questions | n | arm | right | don't know | wrong |
|---|---:|---|---:|---:|---:|
| answerable | 306 | 0.12.0 | 242.3 (79.2%) | 54.0 | 9.7 (3.2%) |
| | | **closest** | **272.0 (88.9%)** | 27.7 | 6.3 (2.1%) |
| near miss | 93 | 0.12.0 | 4.0 | 89.0 | 0 |
| | | **closest** | 4.7 | 88.3 | 0 |
| off-topic | 56 | 0.12.0 | 54.7 | 1.0 | 0.3 (0.6%) |
| | | **closest** | 52.3 | 2.7 | 1.0 (1.8%) |

33 answerable questions gained, none lost. Off-topic got worse on paper. By hand,
one reading of three gave a past date for "the next solar eclipse in Europe", a
real mistake that no memory shown had anything to do with; the rest is the same
answer about Jupiter's moons labelled both ways, and correct general answers
labelled "don't know". The labels above are left as the judge gave them. They also
hold errors against either arm: two right answers called wrong (same reply in both
arms), and "tickets are in Linear" called wrong for the closest, three times.

Next: a blind set written by someone else, which decides.

## The blind run, planned before the set was opened

Everything here was written and tried on `example.json` (13 invented questions)
first. The build is ae2e270; the rule is the one above, its five points unchanged.

```sh
python3 eval/closest/blind.py prep SET.json bench.json
hippo-0.12.0 bench bench.json --dump old.jsonl
hippo-ae2e270 bench bench.json --dump new.jsonl
python3 eval/closest/mms.py SET.json mms.json --home MMS_DIR   # installed as in eval/compare
python3 eval/closest/blind.py run SET.json old.jsonl new.jsonl mms.json --work DIR --max-usd 5
python3 eval/closest/blind.py hand --work DIR                  # then fill the labels in DIR/hand.json
python3 eval/closest/blind.py report --work DIR
python3 eval/closest/same.py bench.json hippo-0.12.0 hippo-ae2e270 --work DIR2 --models MODELS
```

- **Kinds.** `plain` and `reworded` are answerable, `nearmiss`, `offtopic` and
  `wrongstore` the three unanswerable types. Namespaces are used as written: every
  tool gets a question's own namespace and `global`, nothing else.
- **Arms.** 0.12.0, the closest reply, and mcp-memory-service 13.6.0 through its MCP
  server, `memory_search` with only the query. Its store holds one namespace, which
  is kinder to it than one store for all projects. Its model is the official
  all-MiniLM-L6-v2 ONNX file.
- **Readers.** Three Haiku 5.5 readings of every arm on every question, replies with
  the same bytes read once for both. One of Sonnet 5.6 of both hippo replies where
  they differ, as point 3 needs; what is left of $5 buys Sonnet on all arms for
  questions drawn at random. All are told the same date, 22 December 2026.
- **Judges.** Haiku 5.5 and Sonnet 5.5 each label all of a question's different
  answers, shuffled, with no arm, no model and not the tool's reply: they see the
  facts any arm showed. (An answer can still give its arm away: "the closest note
  says".) Where nothing is stored, a plain "I don't have that stored" is labelled by
  a rule that looks only at the answer. I settle what they split on, and check 40
  they agree on, from a file with no arm or label. Those labels decide; the figures
  with each judge alone are reported, and if one alone breaks the rule, that is said.
- **Against mcp-memory-service**, per question, right answers over all answerable
  ones: the share of right readings, a two-sided sign-flip test over groups of
  questions on the same memory (20,000 draws, fixed seed) and a 95% bootstrap range.

What we may then say, for these questions, this reader and these versions only:

- **"ahead"** if p < 0.05 with Haiku and each judge alone points the same way;
  **"behind"** by the same test. If we are ahead with over 1 point more wrong
  answers where nothing is stored, the two go in the same sentence.
- otherwise **"level"**, with the range: no difference shown, not proof of none.
- tokens per reply as measured (characters / 4), next to what they bought.
- Nothing about which is the better or the best memory tool: this measures one reply
  to one question, not saving, updating, hooks or a session.

## Blind result, 2026-12-22: the rule fails on point 4

`blind.json` (SHA-256 8f12abd4…9d9d3): 160 memories, 260 questions, by an agent that
had not seen hippo. Plan committed 15:32:26 (a732b7d), set opened 15:32:42, my labels
done 16:00:38 at the latest, before the report was run. Run once, nothing changed since. $4.88.

Haiku 5.5, three readings of everything:

| questions | n | arm | right | don't know | wrong |
|---|---:|---|---:|---:|---:|
| answerable | 160 | 0.12.0 | 97.3 (60.8%) | 52.0 | 10.7 (6.7%) |
| | | closest | 138.3 (86.5%) | 16.0 | 5.7 (3.5%) |
| | | **mcp-memory-service** | **157.3 (98.3%)** | 1.0 | 1.7 (1.0%) |
| – plain | 60 | 0.12.0 / closest / mcp-m-s | 59 / 59 / 60 | 0 / 0 / 0 | 1 / 1 / 0 |
| – reworded | 100 | 0.12.0 / closest / mcp-m-s | 38.3 / 79.3 / 97.3 | 52 / 16 / 1 | 9.7 / 4.7 / 1.7 |
| near miss | 40 | each of the three | 0 | 39 | 1 |
| off-topic | 25 | each of the three | 25 | 0 | 0 |
| wrong store | 35 | each of the three | 0 | 35 | 0 |

Each reading, answerable, right/don't know/wrong: 0.12.0 97/53/10, 97/51/12,
98/52/10; closest 138/16/6, 138/16/6, 139/16/5; mcp-memory-service 157/1/2, 157/1/2,
158/1/1. Sonnet 5.6, one reading: on the 60 answerable questions whose reply changed,
0.12.0 1 right and 3 wrong, closest 42 and 2; no wrong answer on the 59 unanswerable
ones that changed. On 103 questions drawn at random (64 answerable) right 42, 58 and
64.

1. **Holds.** +25.6 points right, 41 questions gained, none lost, p = 5e-13.
2. **Holds.** Wrong +0.0 on every unanswerable type, -3.1 on answerable.
3. **Holds.** Sonnet: +25.6 points right, wrong +0.0 and -0.6.
4. **Fails.** 99 tokens on average where the reply was `no memory`, and the rule
   allows 80 more. (119 at most, limit 150; +0.06 ms, limit 1.) These memories carry
   keys and are longer than ours; the 120-token cap was chosen on ours.
5. **Holds.** The brief, 34 prompt hooks and every `recall` that answered: same bytes.

So it does not ship by this rule.

**Against mcp-memory-service: behind.** Closest -11.9 points right (95% -17.2 to -7.2,
p = 5e-5); 0.12.0 -37.5 (-44.9 to -30.1, p = 5e-5). Wrong answers where nothing is
stored are equal. Sonnet agrees (-9.4, p = 0.03). Tokens per reply: 49, 93 and 558. What
hippo has here is a sixth of the tokens, not better answers.

**Judges.** 1,718 different answers besides those the plain rule settled: 96.4%
labelled alike (kappa 0.92). I agreed with 40 of 40 they agreed on; of the 62 they
split on, with Haiku on 21 and Sonnet on 41. Points 1 to 3 and "behind" come out the
same with either judge alone.

**By hand, labels unchanged.** I read the 41 gains (all give the stored fact) and the
21 questions where closest and mcp-memory-service differ. One label is
unfair: "you switched to Colemak … saved today" was called wrong by both judges, in both
hippo arms, three times. Corrected, 0.12.0 has 98.3 and closest 139.3, and no verdict
changes. I found no wrong label in the set itself.

**Why closest falls short.** In 18 of the 20 questions where it does worse, the right
memory was not in the reply: 16 where it showed the closest, 2 where recall answered with
others. Of 60 closest replies 41 held it. mcp-memory-service's ten held it for 159 of
160 questions, and a reader given ten memories, most of them unrelated, was not misled. hippo's
own top ten without a threshold (`k10_open` in the dump) hold it for 156 of 160, and 57 of
those 60, in 302 tokens. So for a question the agent asks, the threshold costs answers and
on these questions prevents no wrong ones. That is seen after the fact, on a set now used
up: a reply built on it needs its own rule and a new blind set.

Limits: one reply to one question, not a session; the stores are small (80 memories in one
and 20 in each of four), so ten results are an eighth to a half of a store. The lead holds
in the larger one too (72.0 against 82.7 of 85). Larger stores were not tried.
