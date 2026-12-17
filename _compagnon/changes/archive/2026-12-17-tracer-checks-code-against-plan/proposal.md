# Proposal: The tracer checks the code against the plan

## Why

Nothing checks that the code a change builds does what its plan says.
At `code.review`, the newcomer judges readability and explicitly leaves
correctness aside, and each expert looks only at its domain; the tracer
checks the plan's consistency, but only before the code exists. A change
can therefore skip a scenario of its specs, add behavior nobody approved
or contradict an accepted decision, and still be archived, its specs then
describing what the code does not do. Only Compagnon knows the plan: a
general code reviewer such as Claude Code Review looks for bugs, not for
the gap between the code and the approved plan.

## What Changes

- The `tracer` serves `code.review` as well as `plan.trace`. At
  `code.review` it checks that every scenario of the change's delta specs
  is implemented, that the code adds no behavior the plan does not ask
  for, that no accepted decision of `_compagnon/decisions/` is
  contradicted, and that the documentation the plan announces is
  updated. It keeps its id, its name and its activation (`always`).
- A built-in role may carry criteria per step: `compagnon roles --at
  <step>` serves only that step's criteria. The tracer's `plan.trace`
  criteria are unchanged.
- `/compagnon-apply` reviews with the tracer at `code.review`, in both
  review modes: its findings go to the review record as any role's, a
  missing scenario being a clear defect within scope that the developer
  implements with a test, and unrequested behavior or a contradicted
  decision being left for a person.
- **BREAKING** A change whose review record already has a
  `## code.review` section without `### tracer` fails validation with
  `review_role_missing`, and archiving refuses it, until the code review
  runs again ("build it" once more) or the change sets
  `roles: { tracer: never }` in its `change.yaml`.
- The evaluation of this change, which decision 0008 asks for before
  merging, is deferred by the user to a full evaluation run on `main`;
  the tracer's evaluation cases at `code.review` go with it, in the
  separate change `tracer-eval-cases`.
- The Roles chapter, the build guide and the review-record guide, in
  English and French, say the tracer reviews the code too.

## Capabilities

### New Capabilities

### Modified Capabilities

- roles
- skills
- review-record

### Removed Capabilities

## Impact

- `assets/roles/tracer.md`; the role parsing of `compagnon-core`
  (`roles.rs`) for criteria per step; `assets/workflows/apply.md` and the
  skills it renders (refreshed by `compagnon update`).
- No change to the JSON contract's shape: `doneWhen` keeps its fields and
  holds the criteria of the step asked.
- No evaluation case in this change: they are in `tracer-eval-cases`.
- Cost: one more reviewing role at `code.review` in every change, a
  sub-agent of its own in the isolated mode.
- Documentation: `roles.md` (the roles table, the steps table, the "Who
  reviews when" diagram, and every passage naming the code-review
  reviewers or their material),
  `guides/build-and-file.md` and `guides/review-record.md`, in both
  editions.
- Out of scope: reading Claude Code Review's findings; general bug
  hunting, which stays with the tests and Claude Code Review.

## Domains

- [ ] security — no input, secret or authorization path changes
- [ ] personal-data — the matches are evaluation fixtures (`user.rs`) holding made-up names only; no personal data is stored or handled
- [ ] user-interface — the matches are the word `role` in Rust code and role files; no interface changes
- [ ] performance
- [ ] operations
- [x] migration

## Release note

- Added: The tracer now also reviews the code at the end of
  `/compagnon-apply`: it checks that every scenario of the plan is
  implemented, that the code adds nothing the plan did not ask for, and
  that no accepted decision is contradicted.
- Changed: **BREAKING** A change already reviewed with an older Compagnon
  fails validation until its code review runs again, or until its
  `change.yaml` sets `roles: { tracer: never }`. Run `compagnon update`
  first: building the change again reviews it as intended only once the
  skills are refreshed.
- Changed: Criteria a project added under `roles.tracer.done_when` now also
  apply when the tracer reviews the code; check that they still fit there.
