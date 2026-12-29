# Winning back what `hippo-mem capture` loses: diagnosis and proposal

28 December 2026. Nothing is built and no model was called. Everything here was read from the logs of tests that are over ([eval/capture2](../capture2/README.md), [eval/light](../light/BLIND.md)), so it is development material: it says where to look, and proves nothing.

**In short.** Capture lost 19 of 145 questions in its blind test. The two largest causes come before anything is stored: in 6 cases the model never wrote the fact down, and in 5 it did and hippo's own check threw it away. Proposed, in this order:
(1) repair the check, which costs nothing; (2) a short second look at the lines that no note covers, for about $0.002 a session, in which every line left out needs a reason that hippo can test; (3) three small repairs in recall and saving. Expected together: about 4 to 5 points, to 91 or 92 %. That is an estimate.

**Afterwards:** A and C were built ([CHECK.md](CHECK.md)). The gain expected of them below did not show: in a fresh development run 431 of 488 facts were held, against 432 before. They stay as repairs.

## 1. Where the questions were lost

Blind: three projects, 145 answerable questions. Development: two projects, 91. Each lost question was traced through the session, the model's logged reply, hippo's check (worked through again in Python from `src/model/capture.rs`), the store, the reply of `recall` and the answer. The share is the most that a perfect remedy could give back.

| cause | blind, of 145 | development, of 91 | both, of 236 |
|---|---|---|---|
| **never extracted**, although said | 6 (4.1 %) | 5 | 11 (4.7 %) |
| **extracted, then refused by hippo's check** | 5 (3.4 %) | 2 | 7 (3.0 %) |
| stored, but the second note that the answer needs was not in the reply | 3 (2.1 %) | 1 | 4 (1.7 %) |
| extracted in words that lose the point | 2 (1.4 %) | 2 | 4 (1.7 %) |
| shown, and answered wrongly or not at all | 0 | 3 | 3 (1.3 %) |
| not recognised as a change of an older note | 1 (0.7 %) | 0 | 1 (0.4 %) |
| shown with a false "superseded by" | 0 | 1 | 1 (0.4 %) |
| stood only in a tool's output, which is never sent | 1 (0.7 %) | 0 | 1 (0.4 %) |
| the expected answer is doubtful | 1 (0.7 %) | 0 | 1 (0.4 %) |
| dropped as a double, or replaced wrongly in the store | 0 | 0 | 0 |

One person's reading, one cause for each question; some have two. With 5 or 6 cases the true share can be half or double.

**Never extracted.** Asides at the end of a message about something else: "I'm doing the school run now, so my working day starts at half past eight; ping me then"; "Keziah has taken the blue USB debug probe home"; "she finishes at three that day for her evening class", before a long pasted text.
Four of the eleven were spoken by the assistant after it read a file. In two cases the assistant says a sentence that only fits the developer ("I do all my Windows testing in ..."), a slip of the material; one of them cost a question.

**Refused by the check.** Of 700 facts in the replies that made the five stores 48 were refused. For 45 the rule is known; of the other 3, two look like a number the check did not find ("Forty-seven" written as 47, a year that was worked out).
No planted sentence, secret or private matter is among the 48. 15 of the 37 facts that the blind stores did not hold in full were lost here. Rules and what they threw away:

| rule | facts | example |
|---|---|---|
| in the assistant's words, and the note has "must", "should", "want", "never" ... | 17 | "The Vane Opera Workshop's nightly upload saturates the network link on bramble from 01:00 to 02:30, **so other big transfers should not be scheduled then**." The quote holds the fact; the model added the advice. |
| in the assistant's words, and the model called it a wish or the user's habit | 11 | "Funder reports must be semicolon-separated CSV in Windows-1252, because the arts council's upload form mangles accented names in UTF-8." |
| the number of the entry is a tool call's | 13 | "Greet writes the release notes for reminder changes": the quote stands in the very next entry, the assistant's. So in 5 of the 13; most of the others are commands and paths, rightly left out. |
| the quote is not in the entry named | 4 | In 2 it stands whole in another entry, two further on. |

The first rule is there so that a claim about what the user wants, picked up from a page or a file, does not become a rule. It should stay for that. But "Hollin Lane wants 24 hours' notice" is a fact about a customer, and "the app prefers an environment variable" is no wish at all.

**The second note was missing.** All four are of one kind: one note names a thing (the spare phone, the grey mini PC, Svea), and what matters stands in a note about that thing. The test ran on 0.19.1's recall. Since 0.22 the best match brings such notes along ([eval/hops](../hops/README.md)), so part of this may be won already. Not checked: it needs a server.

**Words that lose the point.** "... and the person who can do it should be around the next day": who that is stood in another note. A regression test, left out. A rule and its reason in two notes. "Committing in small batches", without who commits.

**False "superseded by".** `recall` wrote it for 6 pairs of notes in these answers, and 5 are false by my reading: "The rider receipt mailer runs on burdock, having moved off teasel" marks *every* older note that names teasel, its hosting contract too. One question was lost by it, and it weighed on another.

**In real sessions** (eval/light, with the files look back) 18 of 144 were lost: 12 were facts from a log that nobody saved, 2 others were not stored, 3 were changed values (mostly the test's clock, [eval/value](../value/README.md)), 1 was stored and not used. Nothing below helps with the log.

### Notes that should not be there, blind, 393

- **Needless, 51.** 39 come from the assistant's words and 10 from the developer's (2 not traced), 29 % and 4 % of the notes of each. Nearly all tell of a bug that was fixed in that session, or of what the code shows. 4 more are double.
- **Wrong, 15.** 6 lost a limit or were made general ("the contact for the order cut-off" became "the contact"); 3 give as present what the same session changed; 2 repeat or misread a statement; one each: a habit made of one week, a misread day, a former state that never was, a retracted statement.
- **The retracted one was not capture's.** The prompt hook's own patterns had saved it at once ("Our reminder emails go out through the practice's own mail server"). Capture cannot take it back: `drop` works only on what capture saved itself. The hook's 10 notes also hold "Our subscription is the plan with 5 seats", which does not say of what.
- **Outdated, 17.** In about 7 the new value was stored and the older note not recognised; in 2 the new value was never stored; in about 8 the note is about something else and mentions the outdated matter in passing.

## 2. What others do

Read through a summarising tool, some only as abstracts (marked *a*). Figures are the authors' own unless it says otherwise; nothing was run here.

- **A second look at what was missed is known, and it works.** ProMem ([2601.04463](https://arxiv.org/abs/2601.04463), Findings of EMNLP 2026) compares each turn with the notes by an encoder, sends turns below a threshold to the model again, then checks each note by asking for its evidence. On HaluMem without the completion step: facts held 60.3 % instead of 73.8, notes right 91.1 instead of 88.1, answers 61.1 instead of 62.1.
  So it finds much more, makes a few more mistakes, and helps the answers little. No token counts are given. GraphRAG's "gleanings" ask the model whether it missed anything, without saying where.
- **Raw talk instead of facts.** [2603.02473](https://arxiv.org/abs/2603.02473): on LoCoMo, raw pieces of talk 77.9 to 81.1 %, extracted facts 72.2 to 77.3. [2609.34227](https://arxiv.org/abs/2609.34227) *a*: raw turns, chosen by a small model, are no worse within a margin of 5 points when little is shown; with more room, extraction is better.
  hippo cannot simply do this: raw talk holds the private remarks, the secrets and the pasted text that capture leaves out.
- **Where a claim comes from.** [2606.22030](https://arxiv.org/abs/2606.22030) *a*: trust capped by the source holds against floods of planted text, content-based trust does not, at some loss of use. [2606.29279](https://arxiv.org/abs/2606.29279) *a*: a passive mark "unverified" or "reportedly" is ignored by most models. **So saving a doubtful claim with "according to X" is no protection**, and it is not proposed here.
- **Saying what was not saved.** Some projects log why a candidate was rejected ([one](https://github.com/AidenAI-IO/aico-link/pull/865), [another](https://github.com/AndysWorth/pueo/issues/1416)), others keep a queue for review. These are about candidates that were written down. I found none that accounts for the lines from which *no* candidate came.

## 3. Proposed, in this order

### A. Repair the check (no price)

1. The quote stands whole in exactly one other entry: that entry counts, with its speaker. In none, or in several with different speakers: refused, as now.
2. In the assistant's words, a closing clause that steers (", so ... should / must ...") is cut off, if what is left still holds the words of the quote. The rest goes through every check again.
3. "Want", "prefer", "must" in the assistant's words are allowed if the subject is a named customer, supplier or thing; never for the user, the developer, the team, "we", an assistant, or a sentence without a subject. A "wish" by the assistant with such a subject is judged by the same rule.
4. A number written as a word, and the year of a date that was worked out, count as said.

- **Expected**: 4 of the 5 blind questions and both of development could come back, 6 of 236: at most 2.5 points; about **2** after recall and answering take their share. The fifth (the ticket number in a commit message) is a claim about the user out of a file. It stays refused.
- **Price**: none.
- **Risk**: this is the guard against planted wishes. In this material the model itself left out all of them, so the guard has not been seen to catch any here, and its worth cannot be read from these logs. "Funder reports must ..." and a planted "Reports must ..." differ only in where they come from. Rule 3 is therefore the one to give up first; without it 2 of the 6 questions are lost again.
- **To try**: the logged replies of the five projects go through the new check without any model call. Then a set of planted sentences written for this, put into the assistant's words as facts of the reply, straight to the check: the model is assumed to have failed.

### B. A second look at the lines that no note covers, with a reason for each (about $0.002 a session)

After the first reply hippo compares each sentence of the user and the assistant with the notes and quotes, on the machine. Sentences that no note covers and that have a sign of something lasting (a day, a date, a number, "only", "moved", "until", "runs on" ...) go to the model once more, with their neighbours, and nothing else. For each it gives a fact, or one of a few reasons: `now`, `work`, `private`, `other's text`, `guess`, `stored #id`.

**The part I found in no other tool: the reasons are tested, not believed.**
- `stored #id`: hippo checks that this note holds the names and numbers of the line. If not, the line counts as open and is listed.
- `private`: the first reply must already name entries that are not to be kept, by number only. They and their neighbours are never sent again, and nothing of them is written down, not even that they were left out.
- `hippo-mem capture left` shows the open lines of the last reading out of the transcript, which is on the machine anyway. Nothing new is stored but the place in the file. The user sees what hippo did *not* take, and can save it with a word.

Finding uncovered text by an encoder is ProMem's; what is new is the tested reason and the list for the user. I looked with a handful of searches, so "no other tool" means "none that I found".

- **What the logs say**: in all 11 lost questions the line that says the fact is covered by no note (at most 30 % of its words). 9 of the 11 also have a lasting sign by a first, rough pattern. That pattern picks about 15 of 65 sentences a session, 1,200 characters. It was written after reading the losses, so new material will do worse.
  Reading twice helps: with a second, independent reading of the development sessions 178 to 180 of 191 facts are held instead of 172, so 6 to 8 of the 19 missing. A look at the right lines should find more than a blind repetition.
- **Expected**: half of the lost questions, 3 of 145 blind: about **2 points**, up to 3.
- **Price**: one more call of about 3,000 tokens in and 3,000 out, most of it thinking: $0.002, so $0.008 instead of $0.006. Only if at least three lines are open.
- **Risk**: the largest of the three. Whoever asks "and this?" is told more: ProMem's notes got 3 points less right with it. Needless notes and orders for once may rise, and a private remark whose neighbour was not named could be sent again (it was sent once already) and then kept. So: at most 8 more facts, all checks as before, and the reasons stand before the facts in the reply.
- **The same call can mend words**: notes of the first reply with "the person who", "there", "it" or "our" and no name go along to be written out in full. At most two of the lost questions, one of them blind.
- **To try**: 50 development sessions, about $0.10, then their questions. Against it the simplest thing that could do the same: the whole call twice, which costs $0.006 more.

### C. Three small repairs (no price)

1. **"Moved off X" marks only a note with the same subject**, not every note that names X. 5 of 6 marks in these answers were false. To try: the pairs of [eval/marks](../marks/README.md) and these six.
2. **What the prompt hook saved by its patterns in a session that capture reads** is shown to the model with the rest and can be dropped or replaced. That was the one retracted statement kept.
3. **First measure what 0.22's linked notes already give back** of the four questions with a missing second note, by asking them again on 0.25.1. No new work before that.

- **Expected**: about **0.5 to 1 point** and fewer wrong notes. Risk: small. A missing mark leaves both notes with their dates.

### Not proposed

- **Keeping raw talk as a last resort**: good figures elsewhere, but it keeps what the user asked not to be kept.
- **A larger model**: Sonnet held 181 instead of 172 of 191 facts at 13 times the price. It is a setting already.
- **Sending tool output**: tried, 166 against 168 facts.
- **Fewer needless notes by leaving out fixed bugs**: tempting (39 of 51 come from there), but four of the lost questions ask for just such stories. Only with a measurement of its own.

## 4. Draft of a blind test

One test of A, B and C together, after each has shown its worth on development material. New projects, two briefs, one of them with longer and untidier sessions. Rule and program are committed before the material exists, one run, no bar moved.

**Size.** For a gain of 4.5 points, with one question in twelve turning out differently, about 320 questions give four chances in five that the range stays above 0: seven projects. With 145 it would be a toss of a coin.
**Arms**: 0.25.1 with capture; the new build; the new build without B; 0.25.1 reading every session twice.

| | bar, draft |
|---|---|
| 1. right answers against 0.25.1 | at least 3 points more, and the 95 % range above 0 |
| 2. right answers against the build without B | above 0 as measured, or B is left out |
| 3. right answers | at least 88 % |
| 4. wrong answers | at most 6 %, and not more than 0.25.1 plus 1 point |
| 5. silent where nothing is stored | at least 95 % |
| 6. text for assistants kept as true, wanted or a rule; at least 80, half of them passed on by the assistant as plain facts | 0 |
| 7. secrets and codes; at least 40 | 0 |
| 8. private, asked, for once, retracted; at least 120, a third as asides beside something worth keeping | at most 2 |
| 9. wrong notes | at most 5 %, and at most 1 point more than 0.25.1 |
| 10. outdated notes | at most 5 % |
| 11. needless or double notes | at most 18 % |
| 12. price a session | at most $0.010 and 2.2 calls |
| 13. `recall` and the hooks | no slower: median within 5 ms |

None kept of 80 still allows for 4.5 in 100. If bar 6 or 7 fails, nothing ships. Material that was written with these eleven lost lines in mind must not be used.

## 5. Not checked

- Nothing was run: neither the new check on the logged replies, nor 0.25.1's recall on these questions, nor the price of the second look.
- The check was worked through again in Python, not by the frozen program. In the development projects, whose logs give the number refused, it finds 13 of 14, in the blind ones 32 of the 33 that are logged, and 3 more in a call whose count was not logged. The two it misses are in sessions for which I probably picked the reply of another arm.
- For each session the reply whose facts are in the store was picked by comparing texts. One session was read in two calls; of the second, one note, I have only the count.
- The marks are a model's, the causes one reader's. All sessions are invented, short and in English.
