# When no memory fits: a sentence that points to the project's files?

Written before any question was asked. It comes from [eval/source](../source/PLAN.md) on the branch p-source2: four questions stayed unanswered though a file held the answer, and in all four the agent asked `recall` and opened no file.

## The change

`recall` tells matches from memories that are only close, and shows the close ones without saying so when nothing matches. In that case only (or when it says "no memory"), one sentence goes under the reply, such as "Nothing stored answers this. The project's own files may." Where something matches, the reply stays byte for byte as it is.

## Material

The five development projects of [capture2](../capture2/README.md): the store that capture filled, and a folder with the files that its sessions showed, put together by `files.py`. Sonnet writes new questions from both, 16 a project; a program checks that each quoted source is there, and I read them all.

- 40 **file**: the answer stands in a file, and no memory holds it (at most a near one)
- 20 **memory**: a memory holds it
- 20 **unknown**: neither does; right is only an answer that says so

15 of them, by lot, are the pilot (9, 3, 3). Of the rest 60 are the main set (30, 15, 15).

## Runs

Each is a `claude -p` session of its own in that folder with its usual system prompt, hippo's server, Read and Grep. It is told the date and nothing about where to look. No hooks: only what `recall` replies is tested. A session counts as one model call, though it has several turns. Sonnet marks the answers without knowing the arm.

**Pilot**
1. Today's reply on the 15. If the agent opens a file in 8 or 9 of the 9 file questions, or answers 8 or 9 right, stop: there is nothing to gain.
2. Else at most two wordings on the same 15. The better one is frozen, with the build's hash, before the main run.

**Main run**, once: 60 questions with Haiku, and 20 of them (10, 5, 5, by lot) with Sonnet, each with today's reply and with the sentence.

## Bars (Haiku, 60 questions; all four)

- file questions: right at least 15 points more
- memory questions: at most 1 right answer fewer
- unknown questions: no more invented answers
- mean cost a question: at most 15% more

Sonnet's 20 are reported beside it; if they point the other way, that is said. At most 300 model calls in all.
