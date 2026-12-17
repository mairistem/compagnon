## ADDED Requirements

### Requirement: `compagnon status` serves the size of a change

`compagnon status --change <name> --json` SHALL carry a `size` object:

- `limits`: `scenarios`, `groups` and `files`, the limits the change's
  schema declares under `fits:`, each `null` when the schema sets no
  limit on it; `limits` itself is `null` when the schema has no `fits:`;
- `measured`: `scenarios`, the scenario headings of the change's delta
  specs, `groups`, the group headings of its `tasks.md`, and `tasks`, its
  task lines; each is `0` when the file does not exist yet;
- `over`: the names of the measured sizes that exceed their limit, in
  the order `scenarios`, `groups`; empty otherwise, and always empty
  when `limits` is `null`.

`files` has no measure: the files are only known once the change is
implemented. The object is additive: a skill rendered before it ignores
it. Without `--change`, `status` carries no `size` object.

#### Scenario: The measure of a planned change

- **GIVEN** a change using the built-in `spec-driven` schema, whose delta
  specs hold 12 scenarios and whose `tasks.md` holds 3 groups holding
  9 tasks in all
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `size.measured` is `{ scenarios: 12, groups: 3, tasks: 9 }`
- **AND** `size.over` is empty

#### Scenario: A measure over its limit

- **GIVEN** a project schema `spec-driven` holding
  `fits: { scenarios: 30 }`, and a change using it whose delta specs hold
  35 scenarios
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `size.over` is `["scenarios"]`

#### Scenario: A change without specs or tasks yet

- **GIVEN** a change with only its `proposal.md`
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `size.measured` is `{ scenarios: 0, groups: 0, tasks: 0 }`

#### Scenario: A schema without limits

- **GIVEN** a change using a project schema without `fits:`, whose delta
  specs hold 200 scenarios
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `size.limits` is `null` and `size.over` is empty

#### Scenario: No size without a change

- **WHEN** the user runs `compagnon status --json` without `--change`
- **THEN** the document carries no `size` object
