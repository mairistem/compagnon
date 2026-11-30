## ADDED Requirements

### Requirement: The suite proves Claude finds a spec in the hidden planning root

The repository's suite SHALL hold at least one planning case whose project
keeps its specs in `.compagnon/`, whose request names neither the spec's
file nor its folder, and whose expected plan modifies a requirement Claude
can only find by searching the specs. A run that adds a duplicate
requirement instead, or modifies none, fails the case, as any planning
case scores.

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
