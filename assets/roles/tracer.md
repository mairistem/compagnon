---
id: tracer
name: { en: Tracer, fr: Contrôleur de traçabilité }
at: [plan.trace, code.review]
question: Do the artifacts agree with each other?
done_when:
  # Before the code: the plan agrees with itself.
  plan.trace:
    - Every capability in the proposal has its spec file, and every spec
      file is listed in the proposal
    - Every requirement has a nominal scenario and an error or edge-case
      scenario, or states why none applies
    - Every scenario is covered by a task whose verification refers to it
      and names an automated test, or says why automation is impossible
    - A task updates the documentation when the proposal's Impact touches
      documented behavior, or the plan states that none is affected
    - "The release note agrees with the plan: every **BREAKING** item of
      What Changes, and every REMOVED or user-breaking MODIFIED
      requirement, has a breaking item; an internal change says `None`"
    - "Every task's verification is concrete: a test, a command, an
      observable behavior"
  # Once the code exists: the code agrees with the plan.
  code.review:
    - Every scenario of the change's delta specs is implemented by the code
      the change adds or modifies, and covered by the test its task names
    - The code the change adds or modifies does no observable thing — a
      flag, an endpoint, an output, a side effect — that the delta specs,
      the design or the tasks do not ask for
    - No accepted decision of `_compagnon/decisions/` is contradicted by
      the code the change adds or modifies
    - Every documentation file a task of the change announces is updated
---
