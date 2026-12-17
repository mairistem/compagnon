# Evaluation: hidden-planning-root

Decision 0008 asks for `compagnon-evals compare` on every step whose skill
text changed. Here every skill names the planning folder, so every step is
concerned; the change to their text is the folder's path only.

## The owner's decision (2026-12-10)

The owner chose not to run the full comparison now (about 300 to 350 US
dollars) and to record only the new planning case into the baseline. The
full comparison of the skills against the baseline is deferred to a later
evaluation run; this change is pushed without it, on the owner's decision.

## The new case, recorded into the baseline

`plan-requirement-hidden-root` (plan.write): a project whose planning
folder is `.compagnon/`, a request naming no path, the doctor's list of
checks to modify. Recorded into `evals/baseline/` with the pinned Claude
Code 2.1.289 and Compagnon 0.8.0, 5 repetitions, 4 jobs:

| Run | Outcome | Requirement `doctor::compagnon doctor runs a fixed list of read-only checks` | Cost (USD) | Duration (s) |
|---|---|---|---|---|
| 1 | scored | modified | 1.35 | 186 |
| 2 | scored | modified | 1.16 | 152 |
| 3 | scored | modified | 1.38 | 187 |
| 4 | scored | modified | 1.42 | 179 |
| 5 | scored | modified | 1.28 | 162 |

5 runs out of 5 found and modified the requirement, none added a duplicate;
6.59 USD in all. The baseline's report lists two failures that predate this
change (the skeptic's false positives, and one repetition of
`plan-decision-yaml-lib`): they are unchanged.
