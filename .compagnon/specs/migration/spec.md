# Migration Specification

## Purpose

Let a project set up with codev, the product's former name, become a
Compagnon project in one explicit command, and make sure Compagnon never works
on a codev layout without saying so.

## Requirements

### Requirement: A project on a former planning root is detected and never used silently

The planning root is `.compagnon/`. The former planning roots are
`_compagnon/` and, before it, `_codev/`. When the first ancestor of the
working directory holding a planning root, current or former, holds a
former one and no `.compagnon/`, every command that needs a project SHALL
fail with the code `legacy_root`, naming the directory and the former
folder found and telling the user to run `compagnon migrate`. No such
command MUST read or write anything under a former planning root;
`compagnon doctor` included, which fails with the same code, and
`compagnon init` run where a former root exists and `.compagnon/` does not
fails with it too and writes nothing. `compagnon migrate`,
`compagnon docs`, `compagnon self-update`, `compagnon completions` and
`compagnon --version` are not affected. When a directory holds
`.compagnon/` and a former root, `.compagnon/` is the project, the former
root is never read, and `compagnon doctor` reports it.

#### Scenario: A command run in a project still on `_compagnon/`

- **GIVEN** a directory `/p` holding `_compagnon/config.yaml` and no `.compagnon/`
- **WHEN** the user runs `compagnon status --json` from `/p/src`
- **THEN** the exit code is 1 and `status[0].code` is `legacy_root`
- **AND** the message names `/p`, `_compagnon/` and `compagnon migrate`
- **AND** nothing under `/p/_compagnon/` is modified

#### Scenario: A command run in a codev project

- **GIVEN** a directory `/p` holding `_codev/config.yaml` and no `.compagnon/`
- **WHEN** the user runs `compagnon status --json` from `/p/src`
- **THEN** the exit code is 1 and `status[0].code` is `legacy_root`
- **AND** the message names `/p`, `_codev/` and `compagnon migrate`

#### Scenario: Init in a project on a former root

- **GIVEN** a directory holding `_compagnon/config.yaml` and no `.compagnon/`
- **WHEN** the user runs `compagnon init --yes`
- **THEN** the command fails with the code `legacy_root`
- **AND** no `.compagnon/` folder and no skill is created

#### Scenario: Doctor in a project on a former root

- **GIVEN** a directory holding `_compagnon/` and no `.compagnon/`
- **WHEN** the user runs `compagnon doctor`
- **THEN** the command fails with the code `legacy_root`

#### Scenario: A leftover former root next to the planning root

- **GIVEN** a directory holding both `_compagnon/` and `.compagnon/`
- **WHEN** the user runs `compagnon status`
- **THEN** the project is read from `.compagnon/`

#### Scenario: No planning root at all

- **GIVEN** a directory with none of `.compagnon/`, `_compagnon/` and
  `_codev/` in its ancestors
- **WHEN** the user runs `compagnon status --json`
- **THEN** `status[0].code` is `no_compagnon_root`

### Requirement: `compagnon migrate` converts a former layout in place

`compagnon migrate` SHALL, from any directory under a project on a former
planning root, `_compagnon/` or `_codev/`:

- rename the former planning root to `.compagnon/`, keeping every file it
  holds;
- for a codev project, also: rename `codev.lock` to `compagnon.lock`;
  rename the key `codev_version` to `compagnon_version` in
  `.compagnon/config.yaml`, keeping its value, its comments and the rest
  of the file byte for byte; rewrite, in the planning files, the markers
  `<!-- codev-review: N -->` and `<!-- codev-corrections: N -->` to their
  `compagnon` form; remove the skills `.claude/skills/codev-*/` whose
  content is the one codev generated;
- install the `compagnon-*` skills of the configured workflows, replacing
  those the running Compagnon generated before;
- replace the managed block of `CLAUDE.md`, the managed section of the
  pull request template and the generated CI workflow
  (`.github/workflows/compagnon.yml`, or the former
  `.github/workflows/codev.yml`) by their current versions, which name
  `.compagnon/`, leaving any hand-written content outside the managed
  blocks untouched.

A generated skill or CI workflow modified by hand SHALL be kept and
reported as kept, never deleted. A skill is judged modified when it no
longer hashes to the checksum it carries; a skill that carries no
checksum, as every skill the 0.6 releases installed, and whose frontmatter
names codev as its generator is taken as generated and replaced — an edit
to it is recovered from version control. The command MUST print every
path it moved, wrote, removed or kept, and support `--json` (contract v1)
and `--dry-run`, which prints the same plan and writes nothing. Run where
`.compagnon/` exists and no former root does, it SHALL complete whatever
former name is still present — `codev.lock`, the `codev_version` key, a
former marker, a generated `codev-*` skill or `codev.yml`, a generated
skill or managed section that still names a former root, a managed CI
workflow that differs from the one the running version generates — and, when
none is left, do nothing, exit 0, and say the project is already
migrated. When an operation fails, it SHALL stop, exit 1 with the code
`migration_incomplete`, name the failing path and the system error, list
the operations already applied, and tell the user to run
`compagnon migrate` again. Before writing anything, it SHALL check that
the running version satisfies the project's version requirement
(`compagnon_version`, or `codev_version` in a codev project); when it does
not, it SHALL fail with `migration_version_unsatisfied`, naming the
requirement and asking the user to widen it, and modify nothing. After
migrating a project that declares git sources, it SHALL say to run
`compagnon sources update`. Run where there is no planning root at all,
it SHALL fail with `no_compagnon_root`. Before moving anything, inside a git repository, it SHALL ask git whether
`.compagnon/` would be ignored; when it would, it SHALL fail with
`planning_root_ignored`, naming the ignoring pattern and its file and
asking the user to add `!.compagnon/` to `.gitignore`, and modify nothing;
`--dry-run` reports the same failure. When a directory holds two
planning roots among `.compagnon/`, `_compagnon/` and `_codev/`, it SHALL
fail with `migration_conflict`, naming them, and modify nothing.

After a move, it SHALL print, in its human and `--json` output (as
`warning` status entries, code `ci_pin_outdated`), every CI configuration
it does not rewrite that runs Compagnon — a `.gitlab-ci.yml`, a workflow
kept as edited by hand or taken over — saying to raise the version it
installs to one that knows `.compagnon/`; and, as an `info` entry, that
everyone working on the project must update Compagnon before pulling the
move, since an older version does not find `.compagnon/`.

The text of specs, decisions and changes is the user's: `compagnon migrate`
MUST NOT rewrite the prose of the planning files.

#### Scenario: Migrating a project on `_compagnon/`

- **GIVEN** a project with `_compagnon/config.yaml`,
  `_compagnon/compagnon.lock`, `.claude/skills/compagnon-propose/SKILL.md`
  as Compagnon 0.7 generated it, a `CLAUDE.md` with a managed block and
  `.github/workflows/compagnon.yml` as Compagnon generated it
- **WHEN** the user runs `compagnon migrate`
- **THEN** `.compagnon/config.yaml` and `.compagnon/compagnon.lock` exist
  and `_compagnon/` no longer exists
- **AND** the skill, the managed block of `CLAUDE.md` and the CI workflow
  name `.compagnon/` and no longer `_compagnon/`

#### Scenario: Migrating a codev project in one run

- **GIVEN** a project with `_codev/config.yaml` holding
  `codev_version: ">=0.6"`, `_codev/codev.lock`,
  `.claude/skills/codev-propose/SKILL.md` as codev generated it, and a
  `CLAUDE.md` with a managed block
- **WHEN** the user runs `compagnon migrate`
- **THEN** `.compagnon/config.yaml` holds `compagnon_version: ">=0.6"` and
  neither `_codev/` nor `_compagnon/` exists
- **AND** `.compagnon/compagnon.lock` exists and `.compagnon/codev.lock`
  does not
- **AND** `.claude/skills/compagnon-propose/SKILL.md` exists and
  `.claude/skills/codev-propose/` does not
- **AND** the managed block of `CLAUDE.md` names `/compagnon-propose`

#### Scenario: Dry run

- **GIVEN** a project on `_compagnon/`
- **WHEN** the user runs `compagnon migrate --dry-run --json`
- **THEN** the planned moves, writes and removals are listed
- **AND** no file of the project is modified

#### Scenario: A hand-edited skill is kept

- **GIVEN** a project on `_compagnon/` whose
  `.claude/skills/compagnon-apply/SKILL.md` was edited by hand
- **WHEN** the user runs `compagnon migrate`
- **THEN** the edited skill is unchanged and reported as `kept_modified`

#### Scenario: A skill installed by codev 0.6 is replaced

- **GIVEN** a codev project whose `.claude/skills/codev-propose/SKILL.md`
  is exactly as codev 0.6.1 wrote it, with no checksum
- **WHEN** the user runs `compagnon migrate`
- **THEN** `.claude/skills/codev-propose/` no longer exists
- **AND** `.claude/skills/compagnon-propose/SKILL.md` is installed

#### Scenario: Already migrated

- **GIVEN** a project with `.compagnon/`, no former root, and skills,
  managed sections and CI workflow generated by the running Compagnon
- **WHEN** the user runs `compagnon migrate`
- **THEN** the exit code is 0, nothing is written, and the output says the
  project is already migrated

#### Scenario: Migrating a project whose `.gitignore` holds `.*`

- **GIVEN** a git repository on `_compagnon/` whose `.gitignore` holds `.*`
- **WHEN** the user runs `compagnon migrate --json`
- **THEN** the exit code is 1 and `status[0].code` is `planning_root_ignored`
- **AND** the message names `.*`, `.gitignore` and `!.compagnon/`
- **AND** `_compagnon/` is unchanged and no `.compagnon/` exists

#### Scenario: A pipeline migrate does not own is reported

- **GIVEN** a project on `_compagnon/` whose `.gitlab-ci.yml` installs
  Compagnon with `COMPAGNON_VERSION=0.7.0`
- **WHEN** the user runs `compagnon migrate --json`
- **THEN** the move succeeds and `status` holds a `warning` with the code
  `ci_pin_outdated` naming `.gitlab-ci.yml`
- **AND** `.gitlab-ci.yml` is unchanged

#### Scenario: Two planning roots present

- **GIVEN** a directory holding both `_compagnon/` and `.compagnon/`
- **WHEN** the user runs `compagnon migrate --json`
- **THEN** the exit code is 1, `status[0].code` is `migration_conflict`
- **AND** the message names both folders and no file is modified

#### Scenario: No planning root

- **GIVEN** a directory with none of `.compagnon/`, `_compagnon/` and
  `_codev/` in its ancestors
- **WHEN** the user runs `compagnon migrate --json`
- **THEN** the exit code is 1 and `status[0].code` is `no_compagnon_root`

#### Scenario: An interrupted migration is completed by a second run

- **GIVEN** a migration that failed after renaming `_compagnon/` to
  `.compagnon/`, leaving the skills and `CLAUDE.md` naming `_compagnon/`
  and `.github/workflows/compagnon.yml` pinned to 0.7.0
- **THEN** that run exited 1 with `migration_incomplete`, naming the
  failing path and the operations applied
- **WHEN** the user runs `compagnon migrate` again
- **THEN** the skills, `CLAUDE.md` and the CI workflow are refreshed, and
  the project matches a migration that never failed

#### Scenario: A version requirement the running Compagnon does not satisfy

- **GIVEN** a project on `_compagnon/` whose config holds
  `compagnon_version: "^0.7"`
- **WHEN** the user runs `compagnon migrate` with Compagnon 0.8.0
- **THEN** the command fails with `migration_version_unsatisfied` naming
  `^0.7`
- **AND** no file is modified

#### Scenario: The pull request template is migrated

- **GIVEN** a project on `_compagnon/` whose
  `.github/pull_request_template.md` holds a managed section naming
  `_compagnon/changes/` and hand-written text
- **WHEN** the user runs `compagnon migrate`
- **THEN** the managed section names `.compagnon/changes/` and the
  hand-written text is unchanged

#### Scenario: Prose is left alone

- **GIVEN** a project on `_compagnon/` whose spec says "see
  `_compagnon/decisions/`"
- **WHEN** the user runs `compagnon migrate`
- **THEN** the moved spec still says "see `_compagnon/decisions/`"

### Requirement: An inherited source on a former layout is refused with its fix

When a source declared under `sources:` in `.compagnon/config.yaml` holds
the configuration of a former planning root (`_compagnon/config.yaml` or
`_codev/config.yaml`) and no `.compagnon/config.yaml`, the commands that
read sources SHALL fail with `legacy_source`, naming the source and both
possible causes with their fix: the source is not migrated yet (its
maintainers run `compagnon migrate` in it), or, for a git source, the
pinned commit predates its migration (run `compagnon sources update`).
Compagnon MUST NOT read it, and MUST NOT modify it.

#### Scenario: A shared standards repository not migrated yet

- **GIVEN** a project whose source `standards` is a repository holding
  only `_compagnon/config.yaml`
- **WHEN** the user runs `compagnon validate --json`
- **THEN** `status[0].code` is `legacy_source` and the message names
  `standards`, `compagnon migrate` and `compagnon sources update`
- **AND** the source's files are unchanged

#### Scenario: A codev source is refused the same way

- **GIVEN** a project whose source `standards` holds only
  `_codev/config.yaml`
- **WHEN** the user runs `compagnon validate --json`
- **THEN** `status[0].code` is `legacy_source`

#### Scenario: A migrated source is read as usual

- **GIVEN** a project whose source `standards` holds
  `.compagnon/config.yaml`, with or without a leftover former root
- **WHEN** the user runs `compagnon validate`
- **THEN** the source is read from its `.compagnon/` folder and no
  `legacy_source` is reported

### Requirement: The binary run under its former name says it is Compagnon

When the running executable's file name, without extension, is `codev`,
every command SHALL first print on stderr one line saying that codev is
now Compagnon and that the executable should be renamed `compagnon` or
reinstalled with the installer, then behave exactly as `compagnon`. With
`--json`, stdout MUST stay a valid JSON document.

#### Scenario: Run as `codev` after a self-update

- **GIVEN** the Compagnon binary installed at `~/.local/bin/codev`
- **WHEN** the user runs `codev --version`
- **THEN** stderr holds one line naming `compagnon`
- **AND** stdout holds the Compagnon version

#### Scenario: JSON output stays clean

- **GIVEN** the Compagnon binary installed under the name `codev`
- **WHEN** the user runs `codev status --json`
- **THEN** stdout parses as a JSON document
