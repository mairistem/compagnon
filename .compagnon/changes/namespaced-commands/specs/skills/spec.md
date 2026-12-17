## ADDED Requirements

### Requirement: Each workflow is a command invoked as `/compagnon:<workflow>`

Every workflow Compagnon installs SHALL be a Claude Code command file at
`.claude/commands/compagnon/<workflow>.md`, which Claude Code invokes as
`/compagnon:<workflow>` and which Claude may also start on its own from
its `description`. Wherever Compagnon names a workflow for a person or an
agent — a rendered workflow body, the `CLAUDE.md` managed section, the
human output and hints of a command, the fix of a `compagnon doctor`
check, the documentation — it SHALL name it `/compagnon:<workflow>` and
MUST NOT name it `/compagnon-<workflow>`. Compagnon SHALL write no file
under `.claude/skills/`.

#### Scenario: The propose workflow is a namespaced command

- **GIVEN** a project where `compagnon init --yes` just ran
- **WHEN** the user lists `.claude/commands/compagnon/`
- **THEN** it holds `propose.md`, `apply.md` and the other configured
  workflows, and `.claude/skills/` holds no `compagnon-*` folder
- **AND** typing `/compagnon:propose` in Claude Code runs the propose
  workflow

#### Scenario: Rendered bodies name the namespaced form only

- **GIVEN** the workflows rendered by the running Compagnon
- **WHEN** their bodies are searched for `/compagnon-` followed by a
  workflow name
- **THEN** none is found, and the propose body's last step names
  `/compagnon:apply`

#### Scenario: A project not yet updated

- **GIVEN** a project whose workflows are only the former
  `.claude/skills/compagnon-*/SKILL.md`, rendered by an earlier Compagnon
- **WHEN** the user runs `compagnon doctor --json` with the running Compagnon
- **THEN** the `skills` check is `missing` and its fix is
  `compagnon update`

## MODIFIED Requirements

### Requirement: Frontmatter contract of a Compagnon skill

Every workflow file shipped by Compagnon, at
`.claude/commands/compagnon/<workflow>.md`, MUST carry a valid YAML
frontmatter that has no `name` field — the file's path is its identity,
and Claude Code refuses `name` in a command file —, whose `description`
is the workflow's, whose `allowed-tools` field includes at least
`Bash(compagnon:*)`, and whose `metadata.version` matches the version of
the binary that generated it, and whose `metadata.checksum` is the
SHA-256, in hexadecimal, of the file's whole content with that
`checksum` line left out. A file whose content no longer matches its
checksum has been edited by hand.

#### Scenario: Frontmatter parsed by a third-party YAML reader

- **GIVEN** a workflow file shipped by the current version of the binary
- **WHEN** its frontmatter is extracted and passed to a standard YAML parser
- **THEN** the parser returns `description`, `allowed-tools`,
  `metadata.version` and `metadata.checksum` without error, and no `name`
- **AND** `metadata.version` equals the version the binary reports

#### Scenario: Hand edit detected on update

- **GIVEN** a workflow file whose body a user has edited by hand, without
  changing its version
- **WHEN** the user runs `compagnon update` again without `--force`
- **THEN** the file is not overwritten
- **AND** the update report flags it as preserved

#### Scenario: The checksum matches the content

- **GIVEN** a workflow file as the binary renders it
- **WHEN** the SHA-256 of its content without the `checksum` line is
  computed
- **THEN** it equals `metadata.checksum`

### Requirement: `compagnon update` regenerates the skills of the configured workflows

`compagnon update` SHALL write one command file per workflow listed by
`workflows:` in `.compagnon/config.yaml`, or per workflow of the default
catalog when the key is absent, at
`.claude/commands/compagnon/<workflow>.md`, rendered by the running
Compagnon:

- a missing file is created;
- a file identical to the rendering is left untouched;
- a file stamped with another compagnon version is rewritten;
- among the files stamped with the running version, one whose content
  matches its own checksum is Compagnon's rendering and is rewritten; one
  whose content no longer matches its checksum is edited by hand and is
  preserved; one without a checksum, rendered before checksums, is
  preserved as edited by hand unless it differs from Compagnon's rendering
  only by the review mode, as the review-mode requirement says, the
  checksum line left out of the comparison;
- with `--force`, every file is rewritten.

For each configured workflow, the former skill folder
`.claude/skills/compagnon-<workflow>/`, when present, SHALL be retired or kept
by its own `SKILL.md`, whatever compagnon version it is stamped with — no
release that writes command files ever wrote a former skill, so every
former `SKILL.md` carries an earlier stamp. It is Compagnon's own
rendering when its content matches its own checksum, or, having no
checksum, when it equals the former rendering of the running version for
either review mode; it is edited by hand otherwise. Without `--force`, a
former folder SHALL be retired — its `SKILL.md` deleted, then the folder
removed, and listed in `retired` — when its `SKILL.md` is Compagnon's own
rendering and the folder holds no other file; it SHALL be kept whole
otherwise. With `--force`, its `SKILL.md` SHALL be deleted whatever it
holds, and the folder removed and listed in `retired` if left empty. A
file other than `SKILL.md` in a former folder MUST never be deleted,
`--force` included: the folder then stays, holding it. Every former
folder left in place SHALL be named in a warning `former_skills_kept`. The
former folder of a workflow that is not configured SHALL be left in
place, `--force` included, and named in the same warning; any other
folder under `.claude/skills/` SHALL be left in place and named nowhere.

An unknown workflow name SHALL be ignored with a warning `unknown_workflow`
listing the workflows this Compagnon provides; the other files are written.
The command file of a workflow no longer listed SHALL be left in place:
`compagnon update` deletes no command file. `Compagnon update` SHALL also
recreate the missing folders of `.compagnon/` and a missing
`.compagnon/config.yaml`, without overwriting any existing file. Its handling
of Compagnon's managed sections is specified by the `init` capability.
Outside a Compagnon project it fails with `no_compagnon_root` and writes
nothing.

The human output SHALL start with `compagnon updated in <project root>`, list
the installed commands as `/compagnon:<workflow>`, then say how many files
were created, updated and retired, or `Nothing to do, everything is
already in place.`, and finally list the preserved files with a hint to
rerun with `--force`, and the former skill folders kept: for a configured
workflow, with a hint to delete them by hand once their edits are
carried over, or to rerun with `--force`; for a workflow that is not
configured, with a hint to delete them by hand, saying `--force` does not
touch them. With `--json`, the document SHALL carry `root`, `created`,
`updated`, `untouched`, `preserved`, `retired` (the former skill folders
removed), `skills` (the configured commands, as `compagnon:<workflow>`),
`integration` and `status` (warnings). The command exits with code 0.

#### Scenario: Missing and outdated skills are written

- **GIVEN** an initialized project whose `explore` command file was
  deleted and whose `sync` command file is stamped with an earlier
  compagnon version
- **WHEN** the user runs `compagnon update --json`
- **THEN** `created` lists `.claude/commands/compagnon/explore.md` and
  `updated` lists `.claude/commands/compagnon/sync.md`
- **AND** both carry the running Compagnon's version stamp

#### Scenario: A second run changes nothing

- **GIVEN** a project where `compagnon update` just ran
- **WHEN** the user runs `compagnon update`
- **THEN** `created`, `updated` and `retired` are empty
- **AND** the human output says `Nothing to do, everything is already in
  place.`

#### Scenario: `--force` rewrites a hand-edited skill

- **GIVEN** a project whose `apply` command file was edited by hand
  without changing its version stamp
- **WHEN** the user runs `compagnon update --force --json`
- **THEN** `updated` lists `.claude/commands/compagnon/apply.md` and
  `preserved` is empty
- **AND** the file is back to what Compagnon renders

#### Scenario: An unknown workflow is ignored with a warning

- **GIVEN** a configuration with `workflows: [propose, bogus]`
- **WHEN** the user runs `compagnon update --json`
- **THEN** `skills` is `["compagnon:propose"]`
- **AND** `status` holds a warning `unknown_workflow` naming `bogus`

#### Scenario: A workflow removed from the configuration keeps its skill

- **GIVEN** a project where every default workflow is installed, then
  `workflows: [propose]` in the configuration
- **WHEN** the user runs `compagnon update`
- **THEN** `.claude/commands/compagnon/apply.md` still exists, unchanged

#### Scenario: A deleted `.compagnon/` folder is recreated

- **GIVEN** an initialized project whose `.compagnon/specs/` folder was deleted
- **WHEN** the user runs `compagnon update --json`
- **THEN** `created` lists `.compagnon/specs/.gitkeep`
- **AND** `.compagnon/config.yaml` is listed in `untouched`, unchanged

#### Scenario: Outside a project

- **GIVEN** a folder with no `.compagnon/` in it or its parents
- **WHEN** the user runs `compagnon update --json`
- **THEN** the exit code is 1 and `status[0].code` is `no_compagnon_root`
- **AND** `root` is `null` and `skills` is empty

#### Scenario: A skill rendered by an earlier build of the same version

- **GIVEN** a project whose `apply` command file was rendered by a build
  of the same version whose text differed, untouched since, with a
  `checksum` line matching its content
- **WHEN** the user runs `compagnon update --json`
- **THEN** `updated` lists `.claude/commands/compagnon/apply.md` and
  `preserved` is empty

#### Scenario: A hand edit of a checksummed skill

- **GIVEN** a project whose `apply` command file a user edited by hand
  after Compagnon rendered it with its checksum
- **WHEN** the user runs `compagnon update --json`
- **THEN** `preserved` lists `.claude/commands/compagnon/apply.md`, left
  as edited

#### Scenario: A hand edit survives no upgrade

- **GIVEN** a project whose `apply` command file a user edited by hand,
  stamped with an earlier compagnon version
- **WHEN** the user runs `compagnon update --json` with a newer Compagnon
- **THEN** `updated` lists `.claude/commands/compagnon/apply.md`, as
  before checksums

#### Scenario: A skill rendered before checksums

- **GIVEN** a project whose `apply` command file has no `checksum` line,
  is stamped with the running version and differs from its rendering
- **WHEN** the user runs `compagnon update --json`
- **THEN** `preserved` lists it, as before checksums existed

#### Scenario: Former skills Compagnon rendered are retired

- **GIVEN** a project whose workflows are the former
  `.claude/skills/compagnon-*/SKILL.md`, rendered by an earlier Compagnon and
  untouched since
- **WHEN** the user runs `compagnon update --json`
- **THEN** `created` lists each `.claude/commands/compagnon/<workflow>.md`
  and `retired` lists each `.claude/skills/compagnon-<workflow>/` folder
- **AND** those folders no longer exist, and `status` holds no
  `former_skills_kept` warning

#### Scenario: A former skill edited by hand is kept and named

- **GIVEN** a project whose former `.claude/skills/compagnon-apply/SKILL.md`
  is stamped with an earlier compagnon version and no longer matches its
  checksum
- **WHEN** the user runs `compagnon update --json`
- **THEN** `.claude/commands/compagnon/apply.md` is created, the former
  folder is left as it is and not in `retired`
- **AND** `status` holds a warning `former_skills_kept` naming
  `.claude/skills/compagnon-apply/`, and the human output says to delete
  it by hand or rerun with `--force`

#### Scenario: A former folder holding another file is kept

- **GIVEN** a project whose former `.claude/skills/compagnon-propose/`
  holds Compagnon's untouched `SKILL.md` and a `notes.md` written by a user
- **WHEN** the user runs `compagnon update --json`
- **THEN** the folder and both files are left in place, and the warning
  `former_skills_kept` names it
- **AND WHEN** the user runs `compagnon update --force --json`
- **THEN** `SKILL.md` is deleted, `notes.md` and the folder remain, the
  folder is not in `retired`, and the warning still names it

#### Scenario: The former folder of an unconfigured workflow is kept

- **GIVEN** a project with `workflows: [propose]` whose former
  `.claude/skills/compagnon-apply/SKILL.md` is Compagnon's untouched
  rendering
- **WHEN** the user runs `compagnon update --json`, then
  `compagnon update --force --json`
- **THEN** after each run the folder is unchanged, not in `retired`, and
  named in a warning `former_skills_kept`, with the hint to delete it by hand
  that says `--force` does not touch it

#### Scenario: Another folder under the skills directory is untouched

- **GIVEN** a project with `.claude/skills/compagnon-helper/SKILL.md`, a
  skill of the team's own whose name is no workflow of the catalog
- **WHEN** the user runs `compagnon update --force --json`
- **THEN** the folder is unchanged and named in no field of the document

#### Scenario: A former skill from before checksums

- **GIVEN** a project whose former `.claude/skills/compagnon-sync/SKILL.md`
  has no `checksum` line, is stamped with an earlier compagnon version and
  differs from the former rendering of the running version
- **WHEN** the user runs `compagnon update --json`
- **THEN** the folder is kept and named in `former_skills_kept`
- **AND WHEN** the user runs `compagnon update --force --json`
- **THEN** the folder is in `retired` and no longer exists
