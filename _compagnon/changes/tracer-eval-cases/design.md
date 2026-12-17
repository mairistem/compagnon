# Design: Evaluation cases for the tracer's code review

## Context

The evaluation suite loads each case's role and step and refuses a role
at a step it does not serve, which the tracer does at `code.review` only
once `tracer-checks-code-against-plan` is merged. The test
`every_case_has_a_baseline_observation` fails for any case without a
recorded observation in `evals/baseline/`. The coverage rule
(`COVERAGE`, `coverage_gaps` in `evals/src/case.rs`) counts cases per
role whatever their step.

## Goals / Non-Goals

**Goals**: the tracer's code review is measured by the full run on
`main`, against a bar set before the run.

**Non-Goals**: no change to the tracer or the skills; no new runner
option. A mixed or inline step's other roles are not part of these
cases: the runner turns every other role off.

## Decisions

### Decision: Merged with the full run, not before

The cases land in the same pull request as the baseline the full run
records, so `main` never holds a case without its observation.

**Alternatives considered**: merging the cases first and recording later
— `main` would fail its tests in between. Recording only these four cases
now — declined by the user, to spend the evaluation once.

### Decision: A coverage rule per step for the tracer

`STEP_COVERAGE` counts the tracer per step, since its two steps check
different things; `COVERAGE` keeps the other roles as they are.

**Alternatives considered**: raising the tracer's per-role minimum — four
`plan.trace` cases would then satisfy it without any `code.review` case.

Decision 0008 is what this change completes for
`tracer-checks-code-against-plan`.

## Risks / Trade-offs

- [The tracer misses the seeded gaps in the full run] → the bar is set
  before the run; a miss is reported, and the tracer's criteria are
  revised in a change of their own rather than the bar lowered.
