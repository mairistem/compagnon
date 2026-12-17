---
name: compagnon-explore
description: "Explore an idea, investigate a problem or clarify a need before creating a compagnon change. Use when the request is vague, when several approaches need comparing, or when it is not yet clear what to build. Writes no files. Use for requests like \"let's explore an idea\", \"should we cache the search results?\", « explorons une idée », « aide-moi à y voir clair avant de planifier »."
allowed-tools: "Bash(compagnon:*), Read, Glob, Grep"
license: MIT
metadata:
  generator: compagnon
  version: "0.7.0"
  checksum: "6c3c4168d46cdf8650c77bcbb1222534c35d46d66111ad06ab891de447fd3789"
---

Explore an idea, investigate a problem, clarify a need — without committing
to anything.

**No writing.** This workflow creates no change, no artifact and no code. It
modifies no file. It is a thinking partner, and its only output is a shared
understanding.

---

## Input

A topic, a question, or nothing at all. If the user did not specify anything,
ask:

> What do you want to explore?

## How to explore

**Start with what the repository already knows.** Do not ask the user what
the code can answer. In this order:

```bash
compagnon list --specs          # behaviors already specified
compagnon list                  # changes in progress, to avoid duplicating work
```

Then read the relevant specs, the decisions in effect in
`_compagnon/decisions/`, and the relevant implementation.

**Ask the questions that actually move things forward.** A good question is
about a dependency, a constraint or a trade-off the code cannot settle — not
about a fact you could have looked up. When you ask a question, recommend a
default answer and say why.

**Compare the options candidly.** Two or three approaches, each with what it
costs and what it rules out. A recommendation, not a catalog. If one option
is better, say so.

**Check against existing decisions.** If a direction departs from an
accepted decision in `_compagnon/decisions/`, flag it early: either the direction
changes, or the decision is the thing to propose superseding. Do not silently
reopen a choice that has already been settled.

**Draw when it is clearer than a paragraph.** An ASCII diagram for a data
flow, a state machine or a topology.

## Output

The exploration ends in one of these three ways, and you say which one:

1. **It crystallizes.** Summarize in three points: the problem, the chosen
   approach, the scope. Then offer to plan it, on the last line:
   "I can plan this change — say “plan this change”
   (shortcut: `/compagnon-propose`)."
2. **Information is missing.** Name precisely what is missing and who or
   what can provide it.
3. **It was not worth pursuing.** Say so. An exploration that concludes "this
   is not a problem" or "the code already does it" is a successful
   exploration.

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

## Guardrails

- Write no file. Create no change. Modify no code.
- Do not present an assumption as an observed fact. Say "I assume" when you
  are assuming.
- If the user asks you to implement during the exploration, do not: tell
  them a change is planned first, and why, then offer to plan it — say
  “plan this change” (shortcut: `/compagnon-propose`).