## ADDED Requirements

### Requirement: A schema declares the size of the changes it fits

A `schema.yaml` MAY hold the top-level key `fits:`, a mapping of up to
three limits, each a whole number of at least 1:

- `scenarios`: the scenarios of a change's delta specs;
- `groups`: the groups of tasks of its `tasks.md`, the `## N. …`
  headings;
- `files`: the files of the project its implementation touches.

A limit that is absent SHALL set no limit on that size, and a schema
without `fits:` SHALL set none at all. The built-in `spec-driven` schema
SHALL fit 60 scenarios, 10 groups and 40 files. A project changes these
limits by defining its own schema of the same name, as for any other
part of a schema.

A `fits:` that is not a mapping, or a limit that is not a whole number of
at least 1, SHALL refuse the schema with `schema_invalid`, naming the
schema, the key and the value. A key under `fits:` other than the three
limits SHALL be ignored with a `schema_unknown_key` warning, reported as
any other unknown key of a project schema.

#### Scenario: The built-in schema fits 60 scenarios, 10 groups and 40 files

- **GIVEN** a project that defines no schema
- **WHEN** the user runs `compagnon status --change <name> --json` on a
  change using `spec-driven`
- **THEN** `size.limits` is `{ scenarios: 60, groups: 10, files: 40 }`

#### Scenario: A project schema sets its own limits

- **GIVEN** a project schema `spec-driven` holding
  `fits: { scenarios: 30, groups: 4 }`
- **WHEN** the user runs `compagnon status --change <name> --json` on a
  change using it
- **THEN** `size.limits` is `{ scenarios: 30, groups: 4, files: null }`

#### Scenario: A schema without `fits` sets no limit

- **GIVEN** a project schema `lite` without `fits:`, and a change using it
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `size.limits` is `null`

#### Scenario: A limit that is not a whole number

- **GIVEN** a project schema `lite` holding `fits: { groups: many }`
- **WHEN** a command reads it
- **THEN** it is refused with `schema_invalid`, naming `lite`,
  `fits.groups` and `many`

#### Scenario: A `fits` that is not a mapping

- **GIVEN** a project schema `lite` holding `fits: 5`
- **WHEN** a command reads it
- **THEN** it is refused with `schema_invalid`, naming `lite` and `fits`

#### Scenario: An unknown key under `fits`

- **GIVEN** a project schema `lite` holding
  `fits: { scenarios: 40, lines: 900 }`, and a change using it
- **WHEN** the user runs `compagnon status --change <name> --json`
- **THEN** `status` holds a `schema_unknown_key` warning naming
  `fits.lines`, and `size.limits.scenarios` is `40`
