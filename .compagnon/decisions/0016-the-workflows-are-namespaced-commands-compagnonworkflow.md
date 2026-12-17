---
id: "0016"
title: "The workflows are namespaced commands, /compagnon:<workflow>"
status: accepted
date: 2026-12-17
supersedes: ["0004", "0015"]
---

## Context

Decision 0004 gave each workflow one artifact, a skill folder invoked as
`/compagnon-propose`, and forbade command files; it accepted not offering
a `/compagnon:<verb>` namespace. Decision 0015 restated that the
`/compagnon-*` skills keep their names. The owner asked for the namespace,
and the prefix glued to the verb is easy to mistake for Claude Code's
own commands. Claude Code names a file in a subfolder of
`.claude/commands/` with that folder as a namespace —
`.claude/commands/compagnon/propose.md` is `/compagnon:propose` — accepts
in it the same frontmatter as a skill but `name`, lets Claude start it on
its own, and loads it wherever the repository's `.claude/` is read: the
terminal, cloud sessions and `claude -p`, with no install and no
workspace trust. The change `namespaced-commands` checked this with
Claude Code 2.1.351 (its `verification.md`). An accepted decision
supersedes another whole, so this one restates what 0015 decided and
still holds.

## Decision

Each workflow is one command file Compagnon renders per project at
**`.claude/commands/compagnon/<workflow>.md`**, invoked as
**`/compagnon:<workflow>`**, with no `name` in its frontmatter: its path is
its identity. Compagnon writes nothing under `.claude/skills/`, and names
a workflow only in the `/compagnon:<workflow>` form.

What 0015 decided still holds: the planning root is **`.compagnon/`**,
named by a single constant, and the former roots, `_compagnon/` and
`_codev/`, are refused by every command but `compagnon migrate`, which
converts them. The product is **Mairistem Compagnon**; the `compagnon`
binary, `compagnon.lock`, the `compagnon_version` key, the `COMPAGNON_*`
variables and the `mairistem/compagnon` repository keep their names; the
product's former names and layouts — the former skill folders
`.claude/skills/compagnon-<workflow>/` included — live in one place in the
code, `compagnon_core::legacy`.

## Consequences

- `compagnon update` writes the commands and retires the former skill
  folders it rendered, judged by their own checksum, keeping and naming
  those edited by hand or holding another file.
- The rendering stays per project (Jira tool, review mode, version
  stamp, checksum), which a shared plugin could not carry.
- Command files are "the older format" in Claude Code's documentation,
  still supported; if they go away, the fallback is a plugin folder in
  the repository, which needs workspace trust. The agent target is one
  type, so that move would again be one change.
- The evaluation suite reads the workflow file directly: it does not
  measure whether Claude starts a command on its own.
- Teams on several Compagnon versions see an older `compagnon update`
  bring the former skills back: `compagnon_version` gates only
  `validate`, `sync` and `archive` (0013), so everyone upgrades before
  the result is committed.

## Alternatives considered

- **A plugin from a marketplace** — one rendering for every project,
  files versioned apart from the binary, and marketplaces a repository
  declares are ignored by cloud sessions.
- **A plugin folder in the repository** — loads only after workspace
  trust, absent from cloud sessions and `claude -p`.
- **No prefix** (`/propose`) — collides with Claude Code's commands,
  other tools and a team's own skills.
- **Keeping `/compagnon-<workflow>`** — what 0004 accepted, for an obstacle
  command files remove.
