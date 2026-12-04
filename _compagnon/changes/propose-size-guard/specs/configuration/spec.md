## ADDED Requirements

### Requirement: `propose` is a known configuration key that sets the size limits of a change

`propose` SHALL be a known top-level key of `_compagnon/config.yaml`: it
never produces an `unknown_config_key` warning. Its `split_above` key SHALL
hold up to three limits, each a whole number of at least 1:

- `scenarios`, default 60: the scenarios of the change's delta specs;
- `groups`, default 10: the groups of tasks of its `tasks.md`, the
  `## N. …` headings;
- `files`, default 40: the files of the project its implementation
  touches.

A limit that is absent SHALL take its default. A key under `propose:`
other than `split_above`, or under `split_above:` other than the three
limits, SHALL be ignored with an `unknown_config_key` warning naming it
(`propose.<key>`, `propose.split_above.<key>`). A limit that is not a
whole number of at least 1, or a `propose` or `split_above` that is not a
mapping, SHALL NOT fail the command: the default applies, and the command
reports one `unknown_config_value` warning naming the key, quoting the
value and saying that it accepts a whole number of at least 1.
`compagnon validate` and `compagnon doctor` report these warnings as they
report `unknown_config_key`. An inherited source's `propose` is not read.

`compagnon status --change <name> --json` SHALL carry a `size` object:

- `limits`: `scenarios`, `groups` and `files`, the limits that apply,
  and `origin`, `project` when the project sets at least one valid limit,
  `default` otherwise;
- `measured`: `scenarios`, the scenario headings of the change's delta
  specs, `groups`, the group headings of its `tasks.md`, and `tasks`, its
  task lines; each is `0` when the file does not exist yet;
- `over`: the names of the measured sizes that exceed their limit, in
  the order `scenarios`, `groups`; empty otherwise.

`files` has no measure: the files are only known once the change is
implemented. The object is additive: a skill rendered before it ignores
it. Without `--change`, `status` carries no `size` object.

#### Scenario: Default limits

- **GIVEN** a project with no `propose` key, and a change whose delta
  specs hold 12 scenarios and whose `tasks.md` holds 3 groups holding
  9 tasks in all
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `size.limits` is `{ scenarios: 60, groups: 10, files: 40,
  origin: default }`
- **AND** `size.measured` is `{ scenarios: 12, groups: 3, tasks: 9 }`
- **AND** `size.over` is empty

#### Scenario: The project sets one limit

- **GIVEN** `propose: { split_above: { scenarios: 30 } }`, and a change
  whose delta specs hold 35 scenarios
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `size.limits` is `{ scenarios: 30, groups: 10, files: 40,
  origin: project }`
- **AND** `size.over` is `["scenarios"]`

#### Scenario: A change without specs or tasks yet

- **GIVEN** a change with only its `proposal.md`
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `size.measured` is `{ scenarios: 0, groups: 0, tasks: 0 }`

#### Scenario: A limit that is not a whole number

- **GIVEN** `propose: { split_above: { groups: many } }`
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** the command succeeds and `size.limits.groups` is `10`
- **AND** `status` holds one `unknown_config_value` warning naming
  `propose.split_above.groups` and quoting `many`
- **AND** `compagnon validate --strict` fails on it at its line

#### Scenario: A `propose` that is not a mapping

- **GIVEN** `propose: 5`
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** the command succeeds and `size.limits` holds the defaults with
  `origin: default`
- **AND** `status` holds one `unknown_config_value` warning naming
  `propose`

#### Scenario: `compagnon doctor` reports an invalid limit

- **GIVEN** `propose: { split_above: { groups: many } }`
- **WHEN** the user runs `compagnon doctor`
- **THEN** its `config.keys` check is a warning with the code
  `unknown_config_value` naming `propose.split_above.groups`

#### Scenario: An unknown key under `propose`

- **GIVEN** `propose: { split_above: { scenarios: 40, lines: 900 } }`
- **WHEN** the user runs `compagnon validate`
- **THEN** it reports an `unknown_config_key` warning naming
  `propose.split_above.lines`, and the limit of 40 scenarios applies

#### Scenario: An inherited source's limits are not read

- **GIVEN** an inherited source whose configuration sets
  `propose: { split_above: { scenarios: 10 } }`, and a project that sets
  no `propose`
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `size.limits.scenarios` is `60` and its `origin` is `default`
