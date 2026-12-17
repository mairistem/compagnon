## MODIFIED Requirements

### Requirement: `compagnon init` integrates Compagnon into the repository

Unless opted out, `compagnon init` SHALL write three integration files, after
the skills:

- **`CLAUDE.md`** at the project root, created if missing, holding a Compagnon
  section that tells Claude Code, in English: the repository follows
  spec-driven development with Compagnon; `.compagnon/specs/` describes the current
  behavior and is authoritative; `.compagnon/decisions/` holds accepted
  decisions that are not re-debated; any change of behavior starts with
  `/compagnon-propose` and is implemented with `/compagnon-apply` (or by following
  the change's `tasks.md` when `/compagnon-apply` is not installed), never
  without a compagnon change; trivial fixes (typos, documentation wording) are
  exempt; `compagnon validate` runs before committing. The section lists the
  installed skills.
- **A CI workflow**, for a GitHub repository only — one that has a
  `.github/` folder, or a git remote on `github.com`:
  `.github/workflows/compagnon.yml`, which checks out the repository, installs
  Compagnon with the official installer pinned to the version of the running
  binary (`COMPAGNON_VERSION=<version>`), and runs `compagnon validate --strict`.
  It is not written when that file exists without the Compagnon marker, nor
  when another workflow of `.github/workflows/` already runs
  `compagnon validate`; no other workflow file is ever modified. Outside
  GitHub, no CI file is written or modified and no CI job is printed: the
  CI step is skipped naming the CI file that already runs
  `compagnon validate` — a workflow of `.github/workflows/` or
  `.gitlab-ci.yml` — when there is one, and otherwise with the hint to add
  `compagnon validate --strict` to the project's CI. The same hint is given
  whatever the git remote, GitLab included.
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
  `/compagnon-propose` and `/compagnon-apply`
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

#### Scenario: A GitLab project gets the generic hint, no job

- **GIVEN** a project with no `.github/`, a git remote on `gitlab.com` and
  a `.gitlab-ci.yml` that does not run `compagnon validate`
- **WHEN** the user runs `compagnon init --yes`
- **THEN** `.gitlab-ci.yml` is identical byte for byte
- **AND** the summary reports the CI step as skipped with the hint to add
  `compagnon validate --strict` to the project's CI
- **AND** the human output prints no CI job to paste
- **AND** in `compagnon init --yes --json`, the `ci` entry has
  `action: "skipped"` and `path: null`

#### Scenario: A pipeline already running `compagnon validate` outside GitHub

- **GIVEN** a project with no `.github/` whose `.gitlab-ci.yml` runs
  `compagnon validate --strict`
- **WHEN** the user runs `compagnon init --yes`
- **THEN** `.gitlab-ci.yml` is identical byte for byte
- **AND** the summary reports the CI step as skipped, naming
  `.gitlab-ci.yml` as already running `compagnon validate`
- **AND** in `compagnon init --yes --json`, the `ci` entry has `path: null`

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
