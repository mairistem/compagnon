## ADDED Requirements

### Requirement: The documentation names the hidden planning folder and shows how to see it

Every chapter of both editions, both READMEs and both home pages SHALL
name the planning folder `.compagnon/`, and MUST NOT name `_compagnon/`,
except the section of the command-line reference on `compagnon migrate`,
which describes the move from it. Installation, in both editions, SHALL
say in its beginner text that the folder is hidden and how to see it: in
the Finder (Cmd + Shift + .), in the File Explorer (View, then Hidden
items) and in a terminal (`ls -a`).

#### Scenario: The books name the hidden folder

- **GIVEN** the chapters of both editions, the READMEs and the home pages
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** none names `_compagnon/` outside the `compagnon migrate`
  section of the command-line reference
- **AND** Installation names `.compagnon/`, Cmd + Shift + ., "Hidden
  items" and `ls -a` outside "Under the hood" blocks

#### Scenario: A chapter still naming the former folder is caught

- **GIVEN** a Reviewing a plan chapter that says "open `_compagnon/changes/`"
- **WHEN** the check runs on it
- **THEN** it fails naming the chapter and the line

#### Scenario: An Installation that does not say how to see the folder is caught

- **GIVEN** an Installation chapter that names `.compagnon/` but not `ls -a`
- **WHEN** the check runs on it
- **THEN** it fails naming the chapter and `ls -a`

### Requirement: The command-line reference documents `compagnon migrate`

The command-line reference SHALL hold, in both editions, a
`### compagnon migrate` section with the command's help, saying that it
moves a project from `_compagnon/` to `.compagnon/`, what it refreshes,
that it keeps what was edited by hand, that `--dry-run` writes nothing,
and the codes `migration_conflict`, `migration_incomplete` and
`migration_version_unsatisfied`. It MUST NOT name codev.

#### Scenario: Both references document the migration

- **GIVEN** `reference/cli.md` of both editions
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** each holds `### compagnon migrate`, `.compagnon/`,
  `--dry-run` and the three codes
- **AND** neither names codev

#### Scenario: A reference without the migration or naming codev is caught

- **GIVEN** a `reference/cli.md` without `### compagnon migrate`, and one
  whose migrate section names codev
- **WHEN** the check runs on each
- **THEN** each fails naming the file and what is wrong
