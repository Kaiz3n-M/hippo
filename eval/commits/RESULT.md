# Commit messages as a source of notes: result

**Drop.** Stage 1 missed its mark ([plan](PLAN.md), committed first). Stages 2
and 3 were not run, so nothing here says how well recall would find such
sentences or what harm they would do. Nothing was built.

## Mark 1: at least 5% of commits hold a reason that the tree doesn't say

boltons, 1,575 non-merge commits:

| | Read | Counted by both passes | First pass alone |
|---|---|---|---|
| Commits with a body | all 138 | **33** | 42 |
| Commits with a subject only | 100 of 1,437 | **1** | 3 |
| Estimated share of all commits | | **3.0%** (2.3 to 7.0) | 5.4% |

**Missed: 3.0% against 5%.** It is not a wide miss. The range comes from the
sample of subjects (95%, Wilson) and reaches over the mark, and the first pass
alone would have met it. In commit bodies, which is where the idea looks, the
count is exact: 33 of 1,575, or **2.1%**.

hippo-mem, reported apart: **1 of 60** (the one: a test failed now and then
because its data sat on the near-duplicate cutoff). Its bodies give many
reasons, but comments, CHANGELOG, docs and the plans in `eval/` already say
them.

## Typical

Counted:
- `57cb026`: CI workflows get read-only tokens by default; jobs that write
  declare their own permissions.
- `3e9983d`: `xfrange` now counts as `frange` does; `frange`'s output is the
  compatibility contract and is left as it was.
- `dfd6324`: a test of an error message's wording was dropped, so that exact
  prose is not a lasting contract.

Not counted: most long bodies of recent bug fixes, whose explanation stands
again in a code or test comment of the same commit (`ebc7a8f`, `f1034b0`);
lists of squashed commit titles; release and version bumps.

## Where it can be wrong

- **One outside repository**, a small utility library by few people. A team's
  application code may write more or fewer reasons. No other public clone of
  somebody else's project was on the disk.
- **One judge, who wrote the plan.** The second pass was in the same sitting and
  could not be blind to the first; it only took commits away. Neither pass
  leaned strict: reasons about Python 2 or an old CI service, and plain bug
  explanations, were counted.
- "Not already said" was checked against what each commit itself added (comments,
  docstrings, docs, test comments), not against the whole tree at that commit.
  This counts too many rather than too few.
- A reason in a pull request or an issue that the message only links to was not
  followed.

## Counted commits

Body, both passes: 5eb6cc0 dfd6324 78e8638 3e9983d 8c3fc28 57cb026 1e61524
a2af585 47c8046 1408e27 40a7b47 6505c6b 3d55169 32d95e4 d056712 deedc79 5df7aaf
83e3472 425e43f 5739c69 ba11f0a c15f502 8a088b4 7cc55ba 700a577 230b856 c068fc3
78aff59 d724d8c 5e03690 580142d 0724290 bd63735

Body, first pass only: d45cc41 26a7afa 139d5dc 55a2791 2775011 4abe462 fd77cb8
5650098 18788e8

Subject: 30f1d7d (both passes); 847b41b ad91eb1 (first only)

`python3 -I sample.py BOLTONS_CLONE HIPPO_CLONE OUT_DIR` writes what was read.
