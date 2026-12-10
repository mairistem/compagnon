# Design: The tracer checks the code against the plan

## Context

A built-in role is a markdown file under `assets/roles/`: YAML frontmatter
(`id`, `name`, `at`, `question`, `done_when`, optional `domains`,
`triggers`, `model`) and a knowledge body. `compagnon-core/src/roles.rs`
parses it (`RoleFrontmatter`, `deny_unknown_fields`) into a `Role` whose
`criteria` is one list for every step in `at`. The experts already serve
two steps, `plan.challenge` and `code.review`, with one list that suits
both. The tracer's criteria are about the plan alone, so they cannot
simply be reused at `code.review`.

At `code.review`, `/compagnon-apply` (`assets/workflows/apply.md`, step 5)
runs every role `compagnon roles --at code.review` returns. In the
isolated mode each runs as a sub-agent briefed from `compagnon roles`, the
project's context and rules and `review.material` (the files of the diff);
a sub-agent may read any file of the repository. Validation reports
`review_role_missing` for an active role without a section once a step's
section exists, and archiving runs that validation first.

The evaluation suite loads cases by role and step (`evals/cases/*/
case.yaml`); its `tracer` cases are at `plan.trace`, scored on the plan
they leave. Review cases at `code.review` are scored on the findings they
record.

## Goals / Non-Goals

**Goals**: the tracer checks code against plan at `code.review`, in both
modes, with criteria of its own; nothing changes for `plan.trace`; the
gap is measured before merging.

**Non-Goals**: no general bug hunting; no reading of Claude Code Review's
findings; no new role id; no change to the JSON contract's shape; no
knowledge for the tracer; nothing served at `plan.trace` changes.

## Decisions

### Decision: Criteria per step in the role file, not a second role

`done_when` in a built-in role file accepts a list (every step) or a
mapping from step to list. `Role` keeps its criteria per step, and the
resolution for `--at <step>` picks that step's list; without `--at`, the
first step's, which is the step `at` already reports. A mapping key the
role does not serve fails the load, so a typo in an embedded file breaks
the build's tests rather than silently dropping criteria. The project's
`done_when:` keeps applying to every step, as its specification says.

**Alternatives considered**: a new role (for example `conformity`) at
`code.review`. It would add an id to the catalog, the configuration and
the documentation, while the question — do the artifacts and now the code
agree — is the tracer's. Generic criteria shared by both steps: they
would blur the `plan.trace` criteria the suite already scores.

### Decision: No knowledge body; the criteria and the skill carry the guidance

The tracer gets no knowledge body. Its `code.review` criteria say what to
check; the `apply` skill says what the tracer reads (the change's
proposal, delta specs, design and tasks, the decisions in force), where a
finding is located (the code when it can be cited, otherwise the plan's
heading), and what is not its concern (readability, domains, bugs). In
the isolated mode, the tracer's brief names those planning files, since
`review.material` at `code.review` holds only the diff's non-planning
files. So `plan.trace` serves exactly what it served before: the same
criteria, `knowledge: null`, and the propose skill is untouched.

**Alternatives considered**: a knowledge body with a code-review part. A
role's knowledge is served at every step it serves, so it would change
what the tracer receives at `plan.trace`, and its parts would have to fit
the five allowed knowledge sections (`Scope`, `Signals`, `By stack`,
`References`, `Reporting`).

### Decision: What the review may fix

A scenario left unimplemented is a clear defect within scope: the
developer implements it with the test its task names, as the apply skill
already does for an expert's clear defect. Unplanned behavior and a
contradicted decision are never removed by the review: removing code can
change behavior someone relies on, and a decision may need superseding
rather than obeying. They stay `open` for a person.

**Alternatives considered**: letting the review remove unplanned code.
It would let a reviewer undo work a person may want to keep, against the
skill's rule that only a person decides a behavior change.

### Decision: The breaking validation is accepted, with a way out

Records written before this change lack `### tracer` under
`## code.review`, and validation reports `review_role_missing`. Rather
than weaken that check for old records, the release note marks the item
**BREAKING** and names the two ways out: build the change again, which
re-runs the code review, or set `roles: { tracer: never }` in the
change's `change.yaml`.

**Alternatives considered**: requiring the tracer only in records written
by a newer format. It would add a record format version for a one-time
transition, and leave old changes archived without a plan check anyway.

### Decision: Measured as decision 0008 requires

Four `tracer` cases at `code.review` (three seeded, one control) join the
suite, in at least two stacks, run five times each to record their
baseline observations and to meet the bar the tasks set. The other
reviewing roles' `code.review` cases run once, and `compagnon-evals
compare --quality-only` checks their quality against the baseline: the
question decision 0008 asks of a role change is whether the other roles
keep their quality, and the cost increase is reported, not judged.
`code.implement` is not run. Its cases carry the apply skill through its
review, so the tracer's effect on implementation runs stays unmeasured:
the pull request names that gap. The user chose this reduced run, about
a fifth of the full one's cost, knowing it.

**Alternatives considered**: the full run decision 0008 implies — five
repetitions of every `code.review` case and of `code.implement`, about
100 to 115 USD — declined by the user for its cost. Recording only the
four tracer cases: it would leave the other roles' quality unchecked
next to a new reviewer. Shipping without cases: the suite's coverage
requirement would fail.

Decision 0007 is followed: the skill starts the tracer's sub-agent, the
binary only serves its criteria. Decision 0012 applies unchanged: a model
set on the `tracer` now also applies to its code-review sub-agent.
Decision 0010 says savings come from the review organization: this
change adds a review pass, a cost the comparison reports.

## Risks / Trade-offs

- [One more reviewer per change costs tokens, more in the isolated mode]
  → the comparison reports the cost; a project can turn the tracer off
  per change or for the project, as for any role.
- [The tracer reports false positives on code that a task implies but
  does not name] → the apply skill's tracer paragraph and its isolated
  brief have it read the design and tasks, not only the specs, and the
  control case measures invented findings against a bar set in the tasks.
- [Old records fail validation] → the BREAKING release note and the two
  ways out; a scenario covers the `change.yaml` way out.
- [A typo in a `done_when` mapping drops criteria] → the load fails on a
  step the role does not serve, with a test.

## Migration Plan

Release with the BREAKING note. A project runs `compagnon update` after
upgrading: until then, the new binary serves the tracer at `code.review`
while the installed apply skill does not know it — in the isolated mode
its brief lacks the plan, and the old skill has no rule against removing
unplanned behavior. `compagnon doctor` reports those skills as
`skills_outdated`, and the release note says to update. A project with
changes in progress then either re-runs `/compagnon-apply` on them or sets
`roles: { tracer: never }` in their `change.yaml`. Criteria a project added
under `roles.tracer.done_when` now apply at both steps; the release note
says so. Rolling back is reverting the release: records
written with a `### tracer` section stay valid for an older Compagnon,
which accepts sections of inactive roles.
