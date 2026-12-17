## MODIFIED Requirements

### Requirement: `apply` is a known configuration key that sets the pause between groups

`apply` SHALL be a known top-level key of `_compagnon/config.yaml`: it never
produces an `unknown_config_key` warning. Its `pause` key SHALL take one
of two values:

- `group`: `/compagnon-apply` pauses after each group of tasks;
- `none`: `/compagnon-apply` runs through every task without pausing.

`group` SHALL apply when `apply` or `apply.pause` is absent.

Its `archive` key SHALL take one of two values:

- `auto`: `/compagnon-apply` archives the change itself once nothing is
  left to settle;
- `explicit`: `/compagnon-apply` stops and recommends archiving as the
  next step.

`auto` SHALL apply when `apply` or `apply.archive` is absent.

A key under `apply:` other than `pause` and `archive` SHALL be ignored with an
`unknown_config_key` warning naming it `apply.<key>`, as a key of
`review` is. A value of `pause` other than `group` or `none`, or an
`apply` that is not a mapping, SHALL NOT fail the command: the command
uses `group` and reports one warning with the code
`unknown_config_value`. The warning names `apply.pause`, quotes the
value, lists the accepted values, says that the project may need a newer
Compagnon, and points to `compagnon self-update`. A value of `archive`
other than `auto` or `explicit` SHALL NOT fail the command either: the
command uses `explicit`, the value that keeps a person's request before
the archive, and reports the same warning naming `apply.archive` and
listing `auto` and `explicit`. An `apply` that is not a mapping uses
`group` and `explicit`. `compagnon validate` and
`compagnon doctor` report both warnings as they report
`unknown_config_key`; like any warning, they fail `compagnon validate
--strict` and not `compagnon validate`. An inherited source's `apply` is
not read: how the team implements is its own.

`compagnon status --change <name> --json` SHALL carry an `apply` object
with `pause`, the value that applies, and `origin`: `project` when the
project's configuration sets a valid value, `default` otherwise; and
with `archive`, the archive value that applies, and `archiveOrigin`,
`project` when the configuration sets a valid `archive`, `default`
otherwise. The fields are additive: a skill rendered before them ignores
them.

#### Scenario: Default pause

- **GIVEN** a project whose `_compagnon/config.yaml` has no `apply` key, with
  an active change
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `apply` is `{ "pause": "group", "origin": "default",
  "archive": "auto", "archiveOrigin": "default" }`
- **AND** `status` holds no warning about `apply`

#### Scenario: The project turns the pause off

- **GIVEN** a configuration with `apply: { pause: none }`
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `apply` is `{ "pause": "none", "origin": "project",
  "archive": "auto", "archiveOrigin": "default" }`

#### Scenario: The project keeps archiving explicit

- **GIVEN** a configuration with `apply: { archive: explicit }`
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `apply.archive` is `explicit` and `apply.archiveOrigin` is
  `project`

#### Scenario: An archive value this Compagnon does not know

- **GIVEN** a configuration with `apply: { archive: never }`
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** the exit code is 0
- **AND** `apply.archive` is `explicit` and `apply.archiveOrigin` is
  `default`
- **AND** `status` holds an `unknown_config_value` warning that names
  `apply.archive`, quotes `never`, and lists `auto` and `explicit`

#### Scenario: A value this Compagnon does not know

- **GIVEN** a configuration with `apply: { pause: task }`
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** the exit code is 0
- **AND** `apply.pause` is `group` and `apply.origin` is `default`
- **AND** `status` holds an `unknown_config_value` warning that names
  `apply.pause`, quotes `task`, lists `group` and `none`, and names
  `compagnon self-update`

#### Scenario: An unknown key under `apply`

- **GIVEN** a configuration with `apply: { pause: group, budget: 3 }`
- **WHEN** the user runs `compagnon status --json`
- **THEN** the exit code is 0 and `status` holds an `unknown_config_key`
  warning naming `apply.budget`

#### Scenario: Strict validation with an unknown value

- **GIVEN** a configuration with `apply: { pause: task }` on line 4, and
  no other finding
- **WHEN** the user runs `compagnon validate --strict --json`
- **THEN** the item of kind `config` holds a `warning` finding
  `unknown_config_value` at line 4 of `_compagnon/config.yaml`
- **AND** the exit code is 1

#### Scenario: Strict validation with an unknown archive value

- **GIVEN** a configuration with `apply: { archive: never }` on line 3,
  and no other finding
- **WHEN** the user runs `compagnon validate --strict --json`
- **THEN** the item of kind `config` holds a `warning` finding
  `unknown_config_value` at line 3 naming `apply.archive`
- **AND** the exit code is 1

#### Scenario: An `apply` that is not a mapping

- **GIVEN** a configuration with `apply: 5`
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `apply.pause` is `group` and `apply.archive` is `explicit`,
  both with their origin `default`
- **AND** `status` holds one `unknown_config_value` warning, naming
  `apply.pause` as before, and no second warning for `apply.archive`
