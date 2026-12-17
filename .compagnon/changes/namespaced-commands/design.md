# Design: The workflows become namespaced commands, `/compagnon:<workflow>`

## Context

- One type knows where the workflows go: `ClaudeCode` in
  `crates/compagnon-agents/src/claude.rs`. `SKILLS_ROOT = ".claude/skills"`,
  `skill_name("propose") = "compagnon-propose"`, `skill_file` joins them with
  `SKILL.md`, and `render` writes a frontmatter with `name`,
  `description`, `allowed-tools`, `license` and `metadata` (`generator`,
  `version`, `checksum`). `plan_skills` returns a `SkillsPlan` (a `Plan`
  of effects and the `preserved` paths) that `init`, `update` and the
  refresh after `migrate` share (`crates/compagnon-cli/src/commands.rs`).
- The rendering is per project: the Jira tool is substituted into
  `allowed-tools` and the body, the review mode adds or removes the
  sub-agent tool, the review scale and fragments are expanded. This is
  what rules out a shared plugin (see the proposal).
- The former names are spread as literals: the workflow bodies and the
  `next-steps` fragment (`(shortcut: /compagnon-archive)`, in every body),
  `claude_md_body`, the CLI's help and hints (`main.rs`, `render.rs`),
  `doctor.rs` fixes, `triggers.rs` (planning noise), `docs_checks.rs`
  (which looks for `/compagnon-` in the documentation),
  `evals/src/runner.rs` (requests that say "read
  `.claude/skills/<skill>/SKILL.md`", and the `skill` token source), 53
  documentation files, and about 25 main specs.
- Claude Code (documentation checked on 2026-12-17): a file in a
  subfolder of `.claude/commands/` is named with the folder as a
  namespace — `.claude/commands/frontend/component.md` is
  `/frontend:component`; command files "have been merged into skills",
  take the same frontmatter except `name` and `paths`, may be started by
  Claude on its own, are "the older format and still work"; a cloud
  session loads the repository's `.claude/commands/` as part of the clone.
  A plugin's skills are namespaced too, but a plugin shipped in the
  repository loads only after workspace trust, which a cloud session and
  `claude -p` start without.
- Decisions in force: 0004 (one identity per workflow, **no command
  files**), 0015 (restates that the `/compagnon-*` skills keep their
  names), 0001 and 0002 (the core decides, the shell executes; the agent
  target is the only place that knows the tool), 0007 (Compagnon only
  renders the permission), 0008 (every change to what the agents read is
  evaluated), 0013 (one repository is read by several Compagnon versions).

## Goals / Non-Goals

**Goals**: every workflow is `/compagnon:<workflow>`, from a file Compagnon
renders per project exactly as today; one `compagnon update` moves a
project over without losing a hand edit; nothing Compagnon writes or
prints names the former form; the evaluation suite measures the new
files and shows the text change costs no quality.

**Non-Goals**: no plugin or marketplace (a separate question, for
distribution outside a project); no change to what a workflow does or
says beyond its command names; no alias keeping `/compagnon-propose`
working (a second identity, which is what 0004 protected against);
no automatic edit of `compagnon_version` in a project's configuration;
no `doctor` check for the former folders kept (the `update` warning
names them).

## Decisions

### Decision: Command files under `.claude/commands/compagnon/`, superseding 0004 and 0015

Each workflow is rendered at `.claude/commands/compagnon/<workflow>.md`.
One artifact per workflow still holds, which was 0004's point; what
changes is its kind (a command file, not a skill folder), the one thing
0004 forbade. A new decision, "The workflows are namespaced commands,
`/compagnon:<workflow>`", supersedes 0004 and 0015 together: since a
supersession replaces a decision whole, it restates what 0015 decided and
still holds (the planning root `.compagnon/`, the former roots refused
but by `compagnon migrate`, the product and binary names, `compagnon.lock`,
`compagnon_version`, the `COMPAGNON_*` variables, the former names only in
`compagnon_core::legacy`), and replaces "the `/compagnon-*` skills keep
their names" by the new form. Its context cites the Claude Code
documentation above and task 1's check.

`ClaudeCode` keeps one constant for the root,
`.claude/commands/compagnon`, and one function for the invocation name,
`compagnon:<workflow>`; `render` drops the `name` line. The functions
that knew the former layout move under `compagnon_core::legacy` (as 0015
asks for former names), used only to recognise and retire the former
folders.

**Alternatives considered**:

- **A plugin shipped from a marketplace** — the cleanest namespace, but
  one rendering for every project: the Jira tool, the review mode and
  the version stamp would have to be read at run time, `allowed-tools`
  could not follow the project, the files would follow the plugin's
  version rather than the binary's JSON contract, and a cloud session
  ignores the marketplaces a repository declares.
- **A plugin folder in the repository** (`.claude/skills/compagnon/` with
  a manifest) — keeps the rendering, but loads only after workspace
  trust: absent from cloud sessions, from `claude -p` and from the
  evaluation runs.
- **Dropping the prefix** (`/propose`) — collides with Claude Code's own
  commands, other tools and a team's skills.
- **Keeping `/compagnon-<workflow>`** — what 0004 accepted; the owner asked
  for the namespace, and command files remove the obstacle 0004 named.

### Decision: Task 1 checks Claude Code before anything is built, and can stop the change

Three facts come from documentation, not from a run: the command
appears as `/compagnon:propose`, Claude starts it on its own from its
`description`, and it honours `allowed-tools` (so `compagnon` runs without
a prompt). Task 1 checks them in a throwaway project — in a terminal
session, in a cloud session and with `claude -p` — and records the
result in `verification.md` of this change. If one fails, the change
stops there and goes back to the exploration with what failed; no other
task starts.

**Alternatives considered**: building first and checking at the end —
the whole sweep would be wasted if Claude Code behaves otherwise.

### Decision: The former folders are retired by the rule that already protects hand edits

`update` already knows how to tell Compagnon's rendering from a hand edit:
the checksum. A former folder `.claude/skills/compagnon-<workflow>/` of a
configured workflow is judged by its own `SKILL.md`, **whatever version
it carries** — the version clause of the rule for command files ("another
version: rewrite") must not apply, since every former skill carries an
earlier stamp and a hand edit would be deleted on the first upgrade.
Matching its own checksum (or, with no checksum, equal to the former
rendering of the running version, which the legacy module rebuilds), it
is retired; otherwise it is kept and named in `former_skills_kept`. A
folder holding anything but `SKILL.md` is kept whole. `--force` deletes
the `SKILL.md` whatever it holds, never another file. The former folder
of an unconfigured workflow stays (as its command file would), with a
hint to delete it by hand. This is the judgement
`compagnon_core::migrate` already applies to the codev skills. The planning
stays in `ClaudeCode::plan_skills`, which returns `retired` and
`former_kept` beside `preserved`; the plan deletes `SKILL.md`, then the
emptied folder: `Plan` gains a "remove an empty directory" effect, which
the engine executes and refuses on a non-empty one, so a race leaves
files rather than losing them.

`compagnon migrate` and `compagnon init` plan nothing of their own: their
refresh calls the same planning, so their specs change only to say what
they now install and report (`retired`, `former_skills_kept`). A file other
than `SKILL.md` in a former folder is never deleted, `--force` included:
`--force` only overrides the hand-edit judgement on `SKILL.md`.

**Alternatives considered**:

- **Deleting every former folder** — loses a hand edit without warning,
  which `preserved` exists to prevent.
- **Keeping every former folder** — each workflow would appear twice,
  under two names, in every session, and cost its description twice.
- **Doing it only in `compagnon migrate`** — `migrate` is for planning
  roots; people run `compagnon update` after an upgrade, as the skills ask.

### Decision: Deltas for changed behavior, one sweep for the former names

The requirements whose behavior changes are in the deltas: the
frontmatter contract, the update rule (location, retirement, JSON
fields), what `init` and `migrate` install and report, the `CLAUDE.md`
section, the `doctor` `skills` check (it reads the command files), and
the two places that classify paths (planning noise, the `skill` token
source). The added requirement in `skills`
states the naming rule once. About 25 other main specs name a workflow
in passing (`**WHEN** the user types /compagnon-apply`, a fix
`/compagnon-configure`, a path `.claude/skills/compagnon-apply/SKILL.md` in a
scenario) without their behavior changing; copying each block whole
into a `MODIFIED` delta would add noise and risk losing text at
archive. One sweep task rewrites those mentions in the main specs, as
`hidden-planning-root` did for `_compagnon/`, before the archive and only
outside the requirements the deltas modify (the archive replaces those
by name, so the two never touch the same text), leaving the archives,
`CHANGELOG.md` and decisions 0004 and 0015 as they were.

The `docs` requirements that name `/compagnon-propose` (the first steps,
the README, plain-words requests) are left to the sweep on purpose:
what they require is that the documentation shows the workflow's
command, and the command's text is exactly what the sweep changes, with
`docs_checks.rs` updated in the same task to look for the new form.

**Alternatives considered**: a `MODIFIED` block for every requirement
that names a workflow — some forty blocks, for a rename the added
requirement already makes normative.

### Decision: The JSON contract changes `skills` values and adds `retired`

`skills` lists `compagnon:<workflow>`, the names a person types without
the slash; `created`, `updated` and `preserved` hold the new paths, as
they always held paths; `retired` is added, and the warning code
`former_skills_kept` joins `status`. No shipped skill reads `skills`
(checked with a search of `assets/`), so only scripts are affected; the
release note marks it **BREAKING**.

**Alternatives considered**: keeping `compagnon-<workflow>` in `skills` —
names that would no longer exist anywhere.

### Decision: The evaluation runner follows the files, and every step is compared

The runner's requests name the command and its file
(`.claude/commands/compagnon/<workflow>.md`); the `skill` token source
counts reads under `.claude/commands/compagnon/` and, so that a case tree
holding a former folder is still read right, under `.claude/skills/`.
Each case's tree is rendered by the Compagnon under test, but the cases'
expectations name the commands a reply must or must not give
(`contains: ["/compagnon:propose"]`): they take the new form, and every
check on what a reply says compares both sides with former commands
written in the new form, so the baseline's runs, recorded before, keep
their scores; re-scoring the baseline changes only the checks' labels.
The marker `/compagnon:configure` writes above `context:` follows the same
rule. Because the shortcut text changes in every
workflow body, decision 0008 asks for `compagnon-evals compare` on every
step the suite covers; the baseline is re-recorded only where the path
change itself invalidates it (a measure that counted `.claude/skills/`
reads), with that reason, as `hidden-planning-root` did.

**Alternatives considered**: comparing only the planning step — the
text of every workflow changes, so every step is touched.

## Risks / Trade-offs

- [Claude Code retires or changes command files, "the older format"] →
  the decision names the plugin folder as the fallback; the target is
  one type, so the move would again be one change. Task 1 records the
  Claude Code version checked.
- [A command is started less often by Claude on its own than a skill] →
  task 1 checks it; the evaluation suite reads the file directly and
  does not measure it, which the decision's consequences say.
- [A teammate on an older Compagnon runs `compagnon update` and brings
  the former skills back, beside the commands] → `compagnon_version` does
  not prevent it: it gates only `validate`, `sync` and `archive` (decision
  0013), and released binaries cannot change. The release note and the
  upgrade page tell teams to upgrade everyone before committing the
  result, in one commit, so an older `update` shows as a visible diff;
  raising `compagnon_version` makes older teammates' verdict commands fail,
  which prompts the upgrade; the next `update` with a current Compagnon
  retires the former skills again. Following 0013, the raise comes only
  once the release is out: this repository raises its own then, not in
  this change.
- [A project with former skills edited by hand shows each workflow
  twice] → `former_skills_kept` names the folders after every `update`,
  with the way out (delete by hand, or `--force`).
- [People keep typing `/compagnon-propose` out of habit and get "unknown
  command"] → the release note and the documentation's first steps show
  the new form; the training videos, which cannot be edited, get one
  line on the pages that embed them.
- [The sweep misses a former name] → `docs_checks.rs` and a test over the
  rendered bodies fail on `/compagnon-<workflow>`; the sweep task is
  verified by a search listing only the named exceptions.

## Migration Plan

1. Release: `compagnon self-update` for everyone on the project, then
   `compagnon update` in each project — commands written, former folders
   retired or named — committed as one commit.
2. Once the release is out, teams raise `compagnon_version` in
   `.compagnon/config.yaml` (decision 0013).
3. Rollback: lower `compagnon_version` back to the previous release (or the
   previous release refuses `validate`, `sync` and `archive`), reinstall
   the previous release, run `compagnon update --force`, which writes the
   former skills and the former `CLAUDE.md` section again and pins the
   managed CI workflow back, and delete `.claude/commands/compagnon/` by
   hand, which the previous release does not know.
