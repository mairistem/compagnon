# Proposal: Evaluation cases for the tracer's code review

## Why

The change `tracer-checks-code-against-plan` makes the tracer review the
code against the plan, but its evaluation was deferred by the user to a
full run once everything is merged, to spend the evaluation's tokens once and on an API
key rather than on a personal plan's quota. Its evaluation cases cannot
land before that run: the suite's own test requires a baseline
observation for every case, and only a paid run records one. This change
carries those cases, so that they land with the run that measures them.

## What Changes

- Four `tracer` cases at `code.review` join the suite: a scenario of the
  plan left unimplemented (Rust), behavior the plan does not ask for
  (TypeScript), a contradicted decision (Python), and a control whose
  code follows its plan.
- Three finding categories for them in `evals/categories.yaml`.
- The suite's coverage rule counts the tracer's cases per step: at least
  one seeded case and one control at `plan.trace`, and at least three
  seeded cases and one control at `code.review`.
- The full evaluation, run on this change's branch (`main` with this
  change on top), records the four cases' baseline observations, which
  this change's pull request carries; it checks them against the bar the
  design sets. That bar is an acceptance criterion of this run, not a
  behavior of the suite, so no requirement holds it.

## Capabilities

### New Capabilities

### Modified Capabilities

- role-evaluation

### Removed Capabilities

## Impact

- `evals/cases/` (four new cases), `evals/categories.yaml`,
  `evals/src/case.rs` (the coverage rule and its test),
  `evals/baseline/` (the observations the full run records).
- Depends on `tracer-checks-code-against-plan`, merged first: before it,
  the tracer serves no `code.review` step and the suite refuses these
  cases.
- The evaluation is paid with an API key, not with a personal plan's
  quota: `compagnon-evals run --repeat 5` on a workstation with
  `ANTHROPIC_API_KEY` exported, as CONTRIBUTING.md records a baseline.
  The "Role evaluations" workflow cannot record it: it runs 1 to 3
  repetitions and only uploads its output.
- Documentation: `reliability.md`, in English and French, changes only
  by regeneration with `compagnon-evals docs` once the baseline is
  recorded; no other page changes.

## Domains

- [ ] security — the match is in `tracer-checks-code-against-plan`, on which this branch is stacked; this change touches only `evals/`
- [ ] personal-data — the cases' fixtures hold made-up names only
- [ ] user-interface — the match is in `tracer-checks-code-against-plan`, on which this branch is stacked; this change touches only `evals/`
- [ ] performance
- [ ] operations
- [ ] migration — the match is in `tracer-checks-code-against-plan`, on which this branch is stacked; this change touches only `evals/`

## Release note

None
