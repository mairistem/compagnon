# Proposal: The workflows become namespaced commands, `/compagnon:<workflow>`

## Why

Compagnon's workflows are invoked as `/compagnon-propose`, `/compagnon-apply`…:
a prefix glued to the verb, which decision 0004 accepted as the cost of
having no command files, while regretting it could not offer a
`/compagnon:<verb>` namespace. Claude Code names a file in a subfolder of
`.claude/commands/` with that folder as a namespace —
`.claude/commands/compagnon/propose.md` is `/compagnon:propose` — and
loads it everywhere the skills load today: the terminal, cloud sessions
and `claude -p`, with no install step and no workspace trust. A plugin
would give the same namespace, but a plugin in the repository loads only
after workspace trust, which a cloud session starts without, and a
marketplace plugin cannot carry the per-project rendering (Jira tool,
review mode, version stamp and checksum). The exploration of
2026-12-17 compared the three and recommended the command files.

## What Changes

- **BREAKING** Each configured workflow is rendered at
  `.claude/commands/compagnon/<workflow>.md` and invoked as
  `/compagnon:<workflow>`; `.claude/skills/compagnon-<workflow>/SKILL.md`
  is no longer written. The rendering is unchanged otherwise: same body,
  same project-specific substitutions, `allowed-tools`, version stamp and
  checksum, same hand-edit protection.
- The frontmatter drops `name` (Claude Code refuses it in a command file):
  a command's identity is its path.
- `compagnon update` (and `compagnon init`, `compagnon migrate`, which share it)
  retires the former `.claude/skills/compagnon-<workflow>/` folders that are
  still Compagnon's own rendering (their content matches their own
  checksum, whatever version they carry), and keeps, with a warning
  naming them, those edited by hand or holding another file.
- **BREAKING** The `skills` field of `compagnon update --json` and
  `compagnon init --json` lists the command names, `compagnon:<workflow>`,
  instead of `compagnon-<workflow>`; `created`, `updated` and `preserved`
  hold the new paths, and a new `retired` field lists the former folders
  removed.
- Every place Compagnon names a workflow says `/compagnon:<workflow>`: the
  skills' shortcuts (the next-step fragment and every body), the
  `CLAUDE.md` managed section, the CLI's hints (`init`, `doctor`, the
  top-level help), the documentation in both languages, the READMEs.
- The domain triggers leave `.claude/commands/compagnon/` out as planning
  noise, as they did the former skill folders.
- The evaluation runner points its requests at the command files and
  counts what the agent reads under `.claude/commands/compagnon/` as the
  `skill` token source.
- A new decision supersedes 0004 (single identity, no command files) and
  0015 (which restates that the skills keep the `/compagnon-*` names).

## Capabilities

### New Capabilities

### Modified Capabilities

- skills
- init
- migration
- doctor
- domain-suggestions
- role-evaluation

### Removed Capabilities

## Impact

- **Code**: `crates/compagnon-agents/src/claude.rs` (path, name,
  frontmatter, `CLAUDE.md` body, retirement of the former skills),
  `crates/compagnon-agents/src/target.rs` (the plan gains the retired
  folders), `assets/workflows/` and its fragments (shortcuts),
  `crates/compagnon-cli` (JSON contract `skills`/`retired`, human
  output, hints, help), `crates/compagnon-core/src/doctor.rs` (fix
  strings), `crates/compagnon-core/src/triggers.rs` (noise path),
  `crates/compagnon-core/src/migrate.rs` and its engine (the refreshed
  layout), `evals/src/runner.rs` (requests and token sources).
- **Contract**: `compagnon update --json` / `init --json` change the values
  of `skills` and add `retired` — consumed by no shipped skill, but by
  any script reading it.
- **Users**: everyone retypes `/compagnon:propose` instead of
  `/compagnon-propose`; a project whose former skills were edited by hand
  sees both until it removes them. A teammate on an older Compagnon
  (allowed by `compagnon_version`) would regenerate the former skills.
- **Documentation**: `docs/en` and `docs/fr` (53 files name a workflow),
  `README.md`, `README.fr.md`, `CONTRIBUTING*`, the offline manual. The
  training videos show the former names and cannot be edited: the pages
  that embed them say so once.
- **This repository**: its own `.claude/skills/compagnon-*` are replaced by
  `.claude/commands/compagnon/*.md`, its `CLAUDE.md` section refreshed, its
  main specs swept for the former names.

## Domains

- [ ] security — the rendered `allowed-tools` are unchanged; task 1 checks Claude Code honors them in a command file before anything else
- [ ] personal-data — the change handles no personal data; the matches are recorded evaluation outputs under `evals/baseline/`, not code
- [ ] user-interface — no visual interface changes; the names typed in the chat change, covered by the migration expert and the docs
- [ ] performance — no cache or hot path is added; "cache" appears only in the evaluation specs, about the model's prompt cache in run costs
- [ ] operations — the change touches no `.github/workflows/` file; those matches come from earlier changes on the branch
- [x] migration

## Release note

- Changed: **BREAKING** The workflows are now invoked as `/compagnon:propose`,
  `/compagnon:apply`, `/compagnon:explore`… instead of `/compagnon-propose`…, so
  they never collide with Claude Code's own commands or another tool's.
  Run `compagnon update`: it writes them to `.claude/commands/compagnon/` and
  removes the former `.claude/skills/compagnon-*` it generated, keeping (and
  naming) any you edited by hand. Have everyone on the project upgrade before
  you commit the result: an older Compagnon's `compagnon update` writes the
  former skills back. Raising `compagnon_version` to this release makes an
  older Compagnon refuse `validate`, `sync` and `archive`, which prompts
  the upgrade, but does not stop its `update`.
- Changed: **BREAKING** `compagnon update --json` and `compagnon init --json`
  list the commands as `compagnon:<workflow>` in `skills`, and the removed
  former skills in a new `retired` field.
