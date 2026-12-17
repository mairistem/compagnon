## ADDED Requirements

### Requirement: `compagnon init` installs the commands as `compagnon update` does

`compagnon init` SHALL install the configured workflows as command files
under `.claude/commands/compagnon/`, and retire or keep the former
`.claude/skills/compagnon-<workflow>/` folders, by the rules the `skills`
capability gives `compagnon update`. Its `--json` document SHALL list the
configured commands in `skills` as `compagnon:<workflow>`, the former
folders removed in `retired`, and carry the warning `former_skills_kept`
for each former folder left in place.

#### Scenario: A new project gets commands only

- **GIVEN** a new project with no `.claude/` folder
- **WHEN** the user runs `compagnon init --yes --json`
- **THEN** `skills` lists `compagnon:propose` and the other configured
  workflows, `retired` is empty, and `.claude/skills/` does not exist

#### Scenario: Re-running init on a project with former skills

- **GIVEN** a project initialized by an earlier Compagnon, whose former
  `.claude/skills/compagnon-propose/SKILL.md` is untouched and whose former
  `.claude/skills/compagnon-apply/SKILL.md` was edited by hand
- **WHEN** the user runs `compagnon init --yes --json`
- **THEN** `retired` lists `.claude/skills/compagnon-propose/`, and
  `status` holds a warning `former_skills_kept` naming
  `.claude/skills/compagnon-apply/`, left as edited

## MODIFIED Requirements

### Requirement: `compagnon init` integrates Compagnon into the repository

Unless opted out, `compagnon init` SHALL write three integration files, after
the skills:

- **`CLAUDE.md`** at the project root, created if missing, holding a Compagnon
  section that tells Claude Code, in English: the repository follows
  spec-driven development with Compagnon; `.compagnon/specs/` describes the current
  behavior and is authoritative; `.compagnon/decisions/` holds accepted
  decisions that are not re-debated; any change of behavior starts with
  `/compagnon:propose` and is implemented with `/compagnon:apply` (or by following
  the change's `tasks.md` when `/compagnon:apply` is not installed), never
  without a compagnon change; trivial fixes (typos, documentation wording) are
  exempt; `compagnon validate` runs before committing. The section lists the
  installed commands, each as `/compagnon:<workflow>`, and names no
  `/compagnon-<workflow>` form.
- **A CI workflow**, for a GitHub repository only — one that has a
  `.github/` folder, or a git remote on `github.com`:
  `.github/workflows/compagnon.yml`, which checks out the repository, installs
  Compagnon with the official installer pinned to the version of the running
  binary (`COMPAGNON_VERSION=<version>`), and runs `compagnon validate --strict`.
  It is not written when that file exists without the Compagnon marker, nor
  when another workflow of `.github/workflows/` already runs
  `compagnon validate`; no other workflow file is ever modified. For a GitLab
  repository — a `.gitlab-ci.yml` file or a remote on `gitlab.com` —
  `.gitlab-ci.yml` is never modified and the human output prints a
  ready-to-paste job running `compagnon validate --strict`. Otherwise the CI
  step is skipped with a hint.
- **A pull request template section**, for a GitHub repository only: in the
  first existing template among `.github/`, the project root and `docs/`
  (file name `pull_request_template.md`, in any case), or in a new
  `.github/PULL_REQUEST_TEMPLATE.md` holding only the section. The section
  has a "Compagnon change" line, to fill with the folder under
  `.compagnon/changes/` or "trivial fix, no change", and a checkbox
  "`compagnon validate --strict` passes".

The flags `--no-claude-md`, `--no-ci` and `--no-pr-template` MUST skip the
corresponding file, and `--no-integration` MUST skip all three. No
interactive question is added. `--no-detect` does not affect integration.

#### Scenario: A new GitHub project gets the three files

- **GIVEN** a new project with a `.github/` folder, no `CLAUDE.md` and no
  pull request template
- **WHEN** the user runs `compagnon init --yes`
- **THEN** `CLAUDE.md` holds the Compagnon section and names
  `/compagnon:propose` and `/compagnon:apply`
- **AND** `.github/workflows/compagnon.yml` runs `compagnon validate --strict`
  after installing Compagnon with `COMPAGNON_VERSION=<running version>`
- **AND** `.github/PULL_REQUEST_TEMPLATE.md` holds the "Compagnon change" line
  and the `compagnon validate --strict` checkbox

#### Scenario: A project outside GitHub gets only `CLAUDE.md`

- **GIVEN** a new project with no `.github/` folder, no `.gitlab-ci.yml`
  and no git remote
- **WHEN** the user runs `compagnon init --yes`
- **THEN** `CLAUDE.md` is written
- **AND** no `.github/` folder is created
- **AND** the summary reports the CI and pull request template steps as
  skipped, with the reason

#### Scenario: GitLab CI gets a snippet, not an edit

- **GIVEN** a project with a `.gitlab-ci.yml` file and no `.github/`
- **WHEN** the user runs `compagnon init --yes`
- **THEN** `.gitlab-ci.yml` is identical byte for byte
- **AND** the human output prints a job that installs Compagnon and runs
  `compagnon validate --strict`

#### Scenario: An existing workflow already runs `compagnon validate`

- **GIVEN** a GitHub project whose `.github/workflows/ci.yml` runs
  `compagnon validate --strict`
- **WHEN** the user runs `compagnon init --yes`
- **THEN** `.github/workflows/compagnon.yml` is not created
- **AND** the summary names `ci.yml` as the reason

#### Scenario: A hand-written `compagnon.yml` is left alone

- **GIVEN** a GitHub project whose `.github/workflows/compagnon.yml` exists
  without the Compagnon marker
- **WHEN** the user runs `compagnon init --yes`
- **THEN** the file is identical byte for byte
- **AND** the summary says it is not managed by Compagnon

#### Scenario: Opting out

- **GIVEN** a new GitHub project
- **WHEN** the user runs `compagnon init --yes --no-integration`
- **THEN** neither `CLAUDE.md`, nor `.github/workflows/compagnon.yml`, nor a
  pull request template is created
- **AND WHEN** the user runs `compagnon init --yes --no-ci` on another new
  GitHub project
- **THEN** `CLAUDE.md` and the pull request template are written, and no
  workflow is

#### Scenario: A section written with the former names is refreshed

- **GIVEN** a project whose `CLAUDE.md` managed section, written by an
  earlier Compagnon, names `/compagnon-propose` and `/compagnon-apply`
- **WHEN** the user runs `compagnon update`
- **THEN** the managed section names `/compagnon:propose` and
  `/compagnon:apply`, and no `/compagnon-<workflow>` form
- **AND** the text of `CLAUDE.md` outside the managed section is
  identical byte for byte
