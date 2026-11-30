# Design: Document how Compagnon and Claude Ship follow each other

## Context

`guides/build-and-file.md` sits in the Every day step of the tunnel. It
walks "build it", "check the result" and "archive it", has a diagram and
an example, and stays far under its word cap (about 240 English and 265
French words of prose against 1,200 and 1,500). `guides/team-rollout.md`
sits in the For your team step. Its "Who approves what" section already
names `CODEOWNERS` as what makes approvals binding.

The documentation checks live in `crates/compagnon-cli/src/docs_checks.rs`.
Each check is a pure function returning its problems, with a unit test on
a good and a bad sample and a test over both books (for example
`jira_problems` and `jira_guide_problems`). The French lexicon check
(`anglicisms`) refuses "review" and "pull request" in prose outside
parentheses. It would therefore catch "Claude Code Review" written as is.

What is known of Claude Ship comes from Anthropic's announcement alone:
the two third-party articles could not be read. The pages say no more
than the announcement.

## Goals / Non-Goals

**Goals**: a reader of Every day finds the safe order and its reason in
the page they already read. A team lead finds the two rules where they
set approvals. A check keeps both in both editions.

**Non-Goals**: no change to the skills, the binary's commands, the CI
workflow or the pull request template. No guidance on Code Review's levels
or costs beyond what the announcement says. Decision 0008 does not apply:
no skill, workflow, role or JSON output an agent reads is touched.

## Decisions

### Decision: A section of the existing guide, not a chapter

The Claude Ship section is a `## ` section of `guides/build-and-file.md`,
placed between "Check the result" and "Archive", the place where the order
matters. Its explanation of the review record and the checks goes in an
"Under the hood" block, so that the beginner's text stays short.

**Alternatives considered**: a new chapter `guides/claude-ship.md`. It
would change the tunnel's chapter list, which the docs specification
fixes, and need its own diagram and example. A FAQ entry: a reader
building a change does not open the FAQ.

### Decision: The rules sit in "Who approves what"

The two rules are added under the table of "Who approves what" in
`guides/team-rollout.md`, beside the `CODEOWNERS` sentence that enforces
them.

**Alternatives considered**: a new Claude Ship section in the rollout
guide. It would split approvals across two places.

### Decision: French names the agents after their French equivalent

The French edition writes « la relecture automatique de Claude (Claude
Code Review) », « l'agent qui corrige la demande de fusion (PR
Steward) » once, then the short French name. "Claude Ship" and "Claude
Approvals" hold no word of the lexicon and stay as they are. The
lexicon check stays as it is.

**Alternatives considered**: exempting product names in the lexicon
check. It would weaken a check to save a few words.

### Decision: One check function for each page

`claude_ship_problems(md)` checks the build guide: its section that names
`/ship` also names `compagnon validate --strict`, PR Steward and
`review.md`, holds the archiving request ("archive it" / « archive-la »),
and names `/ship`, then `@claude stop`, before it. `approval_rules_problems(md)` checks that the "Who approves what"
section names Claude Approvals, PR Steward, `_compagnon/changes/`,
`_compagnon/decisions/` and `review.md`, and that none of its sentences
naming `CODEOWNERS` says it blocks or stops a push. Both follow the existing
pattern: a pure function, a unit test on a good and a bad sample, and a
test over both books.

**Alternatives considered**: checking the exact sentences. It would break
on every rewording, while the order and the names are what matters.

## Risks / Trade-offs

- [Claude Ship is a beta and may change its names or behavior] → the
  pages name only the command and the three agents, state no price, and
  the check looks for those names alone: a rename means a one-line edit.
- [Saying PR Steward may edit `review.md` presents an assumption as a
  fact] → the guide says what to forbid and why, not that PR Steward does
  it.
- [Archiving after `/ship` pushes again, which may start another billed
  Code Review and another PR Steward push] → PR Steward is stopped
  (`@claude stop`) before archiving, the check runs again on the archiving
  push, and the "Under the hood" block names the extra billed review.
- [`CODEOWNERS` read as a lock on pushes] → the rollout guide says what it
  enforces (a required approval, under branch protection) and what it does
  not (who pushes), and the check refuses a sentence saying it stops a
  push.
- [The fix when the check fails rests on building the change again, with
  every task already checked] → `/compagnon-apply` goes to its review step
  once every task is checked, and its record check corrects locations and
  evidence, never what a finding says; task 2.1 confirms this behavior in
  `assets/workflows/apply.md` before writing the sentence.

## Open Questions

- The two third-party articles could not be read from this session. If
  they say something the announcement contradicts, the pages may need a
  later wording change. This changes neither the specs nor the tasks.
