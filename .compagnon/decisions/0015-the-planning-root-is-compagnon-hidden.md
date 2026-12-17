---
id: "0015"
title: "The planning root is .compagnon/, hidden"
status: superseded
date: 2026-11-30
supersedes: ["0014"]
---

## Context

Decision 0003 rejected a hidden planning root for one deciding reason, kept
by 0014: search tools ignore hidden directories, so the agent would not
find the specs. That no longer holds for Claude Code: its Grep and Glob
tools list files under hidden directories (checked on 2026-11-30: both find
`.claude/skills/compagnon-apply/SKILL.md`). The owner wants the planning
root beside `.claude/` and `.github/`, so that a project's root lists its
code first. An accepted decision supersedes another whole, so this one
restates what 0014 decided and still holds.

## Decision

The planning root is **`.compagnon/`**, named by a single constant. The
former roots, `_compagnon/` and `_codev/`, are refused by every command
but `compagnon migrate`, which converts them.

What 0014 decided still holds: the product is **Mairistem Compagnon**;
the `compagnon` binary, `compagnon.lock`, the `compagnon_version` key, the
`/compagnon-*` skills, the `COMPAGNON_*` variables and the
`mairistem/compagnon` repository keep their names; the product's former
names live in one place in the code, `compagnon_core::legacy`.

## Consequences

- Projects on `_compagnon/` or `_codev/` are converted by
  `compagnon migrate`; until then, every other command refuses them with
  `legacy_root`, and a source on a former root is refused with
  `legacy_source`.
- The folder is hidden from `ls`, file browsers and `rg` without
  `--hidden`: the documentation says how to show it, and GitHub shows it.
- A `.*` pattern in `.gitignore` would keep the plans out of git:
  `compagnon migrate` refuses to move the folder into an ignored path, and
  `compagnon doctor` reports it.
- The bodies of the other decisions were re-sealed with
  `compagnon decision seal --force` for the folder's path only; 0014 keeps
  its text, the record of the choice made then.

## Alternatives considered

- **Keeping `_compagnon/`** — the owner asked for a dot folder, and the
  reason for a visible one is gone.
- **`compagnon/`, no prefix** — blends in with the code's folders.
- **Reading `_compagnon/` with a warning during a transition** — two
  layouts in every command, and a former layout used without being asked.
