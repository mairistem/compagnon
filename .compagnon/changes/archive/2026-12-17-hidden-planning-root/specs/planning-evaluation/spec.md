## ADDED Requirements

### Requirement: The suite guards planning in a project whose specs are hidden

The repository's suite SHALL hold at least one planning case whose project
keeps its specs in `.compagnon/`, whose request names neither the spec's
file nor its folder, and whose expected plan modifies an existing
requirement: a regression guard that Claude still finds and modifies the
requirement once the folder is hidden. A run that adds a duplicate
requirement instead, or modifies none, fails the case, as any planning
case scores. That Claude Code's search tools list hidden folders is
recorded as evidence in the decision that moves the folder, not proved by
this case.

#### Scenario: The hidden-root case is in the suite

- **GIVEN** `evals/cases/`
- **WHEN** the test suite of `compagnon-evals` runs
- **THEN** it fails if no planning case has its project in `.compagnon/`,
  a request naming no path under it, and at least one `modified`
  requirement

#### Scenario: A request that gives the path away is caught

- **GIVEN** the hidden-root case whose request names `.compagnon/specs/`
- **WHEN** the test suite of `compagnon-evals` runs
- **THEN** it fails, naming the case
