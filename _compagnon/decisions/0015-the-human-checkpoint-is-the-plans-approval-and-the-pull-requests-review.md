---
id: "0015"
title: "The human checkpoint is the plan's approval and the pull request's review"
status: proposed
date: 2026-12-17
---

## Context

The `apply` skill ended on the guardrail "Do not archive yourself. The
user must review first": after every change, a person had to ask for the
archive in a turn of its own. Change `auto-archive-when-settled` lets
the skill archive the change once nothing is left to settle, which moves
the point where a person checks the work. Where that point is, is a
principle of how Compagnon works, not a detail of one change.

## Decision

A person checks a change twice: when they approve its plan, which the
implementation follows task by task, and when they review its pull
request, where the archive — the specs merged, the folder moved — is
part of the diff. Between the two, the review record decides what only
a person can decide: any finding left to decide holds the archive. The
request to archive added a turn, not a check.

Since the pull request is part of the checkpoint, a skill archives on its
own only off the repository's default branch. On the default branch, no
person would see the archive before it is part of the main specs: the
skill ends on the request to archive, as before.

## Consequences

- A change whose review is settled is archived at the end of
  `/compagnon-apply`, in the same branch as its code: one turn fewer per
  change.
- A change of behavior asked for in the pull request's review, once the
  change is archived, is a new change: the archived one is history.
- A team that wants a person between the implementation and the archive
  — one following Claude Ship, for instance — sets
  `apply: { archive: explicit }`.
- A project that works alone on its default branch keeps the explicit
  request.

## Alternatives considered

- **Keeping the request, and only shortening it.** The turn stays, for
  every change.
- **Archiving on the default branch too.** A project working alone on
  its default branch would merge specs no person has seen.
- **Archiving by size, small and medium changes only.** The size says
  how much there is to check, not whether a person checked it; the
  record's state says that, for every size.
