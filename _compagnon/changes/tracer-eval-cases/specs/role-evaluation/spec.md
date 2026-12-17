## MODIFIED Requirements

### Requirement: The suite covers every reviewing role

The suite SHALL hold, for each expert (`security`, `privacy`,
`accessibility`, `performance`, `ops`, `migration`), at least three
seeded cases, two controls, and one seeded case expecting two findings
of different severity; for the `newcomer` and the `skeptic`, at least
two seeded cases and one control; for the `tracer`, at least one seeded
case and one control at `plan.trace`, and at `code.review` at least three
seeded cases and one control. Among the cases, the stacks SHALL include Rust,
TypeScript and Python, and `security` and `privacy` SHALL each have a
Python case.

#### Scenario: The repository's suite meets the minimum

- **GIVEN** the cases under `evals/cases/`
- **WHEN** the test suite of `compagnon-evals` runs
- **THEN** it passes

#### Scenario: A role without a control

- **GIVEN** a suite where the `ops` role has three seeded cases and one
  control
- **WHEN** its coverage is checked
- **THEN** the check fails and names `ops` and the missing control

#### Scenario: An expert without a case of two severities

- **GIVEN** a suite where every `migration` case expects findings of a
  single severity
- **WHEN** its coverage is checked
- **THEN** the check fails and names `migration`

#### Scenario: Security without Python

- **GIVEN** a suite where no `security` case lists the `python` stack
- **WHEN** its coverage is checked
- **THEN** the check fails and names `security` and `python`

#### Scenario: A tracer without code-review cases

- **GIVEN** a suite whose `tracer` cases are all at `plan.trace`
- **WHEN** its coverage is checked
- **THEN** the check fails, naming `tracer` and `code.review`

#### Scenario: A tracer short of code-review cases

- **GIVEN** a suite whose `tracer` has one seeded case and one control at
  `plan.trace`, and two seeded cases and no control at `code.review`
- **WHEN** its coverage is checked
- **THEN** the check fails, naming `tracer`, `code.review`, the seeded
  cases missing and the control missing

#### Scenario: A tracer without plan-trace cases

- **GIVEN** a suite whose `tracer` cases are all at `code.review`
- **WHEN** its coverage is checked
- **THEN** the check fails, naming `tracer` and `plan.trace`
