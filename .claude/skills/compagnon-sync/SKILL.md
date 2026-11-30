---
name: compagnon-sync
description: "Merge the deltas of an already planned compagnon change into the main specs, without moving the change. Use when a new capability must appear in the specs before another change consumes it, or to review the merge before archiving. Does not archive. Use for requests like \"merge the specs of this change without archiving\", \"sync the specs now\", « reporte les spécifications sans archiver », « synchronise les spécifications »."
allowed-tools: "Bash(compagnon:*), Read"
license: MIT
metadata:
  generator: compagnon
  version: "0.8.0"
  checksum: "98fb84c87d7ebbafb2fbbc8f4e2560e1352d996d8b98bf159f2d86edbf1d2c06"
---

Merge a Compagnon change's deltas into the main specs, **without moving the
change**. The change stays active where it is.

**When to use it.** When a new capability must appear in the specs before
another change builds on it, or when you want to review the merge before
archiving. In the normal case, `compagnon-archive` already runs the sync as a
pre-flight step — there is no need to `sync` then `archive` separately.

---

## Suggesting the next step

Whenever you tell the user what to do next — the step after this one, the
way out of a refusal, the fix for a problem you report — give first the
words to say to you, in plain language and in the language the user writes
in, then the command in parentheses as a shortcut: say “archive it”
(shortcut: `/compagnon-archive`). The quoted requests below are written in
English: say them in the user's language. In French, use French words:
« modification » (not change), « compétence » (not skill), « spécification »
(not spec), « déroulé » (not workflow) — say « réalise la modification »,
not « applique le change ». Never present a command as the
only way, and never drop the command a reply below names: it stays, as the
shortcut.

When your reply ends with a next step, end it on that step alone: the last
line holds one quoted request with its shortcut — one request, never a
list of options — so that the user can send it as it is. Name any other
choice before that last line.

## Input

A change name as argument, or nothing (in which case the change is resolved
implicitly if there is only one active change).

## Steps

### 1. Resolve the change and check the planning

Without an explicit name:

```bash
compagnon list
```

- A single active change → use it.
- Several → ask the user, listing the names.
- None → say so and stop.

Then:

```bash
compagnon status --change "<name>" --json
```

**Update check — once per action, before acting.** In this JSON:

- `versionRequirement.satisfied` is `false` → say in one line that this
  project requires Compagnon `<versionRequirement.requirement>`;
- otherwise, `update.available` is `true` and `update.snoozed` is `false`
  → say in one line that Compagnon `<update.latest>` is available, with
  `<update.url>`;
- otherwise, say nothing about updates.

In the first two cases, ask one question with two answers:

- **Update now** → run `compagnon self-update --yes`, report its outcome in one
  line, then continue the action.
- **Later** → for an available update, run `compagnon self-update --snooze`;
  for a requirement, run nothing. Then continue the action.

Never ask again during this action, and never in the middle of it.

If `isPlanningComplete` is `false`, stop: planning is not ready. Name the
missing artifacts and suggest finishing the plan, say “finish the plan of
<name>” (shortcut: `/compagnon-propose`). Do not run `sync`.

### 2. Run the merge in JSON mode

```bash
compagnon sync --change "<name>" --json
```

The JSON received is a `SyncReportV1` — a public, versioned contract.
Fields to use:

- `changeName` — to confirm what is being acted on;
- `created[]` — paths of main specs that were just created;
- `updated[]` — paths of main specs that were just modified;
- `unchanged[]` — paths of specs that were already up to date;
- `status[]` — empty on success.

On a **non-zero exit**, read `status[0].code`:

- If `code == "validation_failed"` → reply with this sentence, said in
  the user's language, and nothing more:
  > The change has errors. Say “show me the errors” and I will list them (shortcut: `compagnon validate <name>`).
  Do not retry, and do not try to fix the change yourself.
- For **any other code** → relay `status[0].message` as is, and stop.

### 3. Report to the user

Expected summary, one line:

> ✓ Synced "`<changeName>`" — `N` spec(s) created, `M` updated,
> `K` unchanged.

Then, if at least one of the `created` or `updated` lists is non-empty,
list them by category, each on its own line:

```
Created:
  <path>
Updated:
  <path>
```

### 4. Finish — suggest archiving if something changed

If `created` or `updated` is non-empty, add **a single line**, without
pressing the point:

> The change is ready to be archived if you want to close the cycle: say “archive it” (shortcut: `/compagnon-archive`).

If both lists are empty (`unchanged` only), suggest nothing — a no-op
sync does not call for an archive.

## Output

What you reported in step 3, plus the step 4 line if applicable. Nothing
more. The skill stops there; the user decides what comes next (review,
archive, or something else).

## Guardrails

- **Never move the change** — the power of `compagnon sync` ends at the
  merge. Moving is the job of `compagnon-archive`.
- **Do not archive** — if the user wanted to archive, they would have
  asked for it.
- **Do not parse any JSON other than `sync`'s** — the skill knows the
  shape of no other contract.
- **Do not hide an error** — if the CLI returns a non-zero exit, relay
  it; do not silently retry.