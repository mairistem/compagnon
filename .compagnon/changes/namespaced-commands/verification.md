# Verification: Claude Code and command files

Task 1.1, run on 2026-12-17 with **Claude Code 2.1.351**, in a throwaway
git project outside this repository holding a copy of `.compagnon/` and two
hand-made command files, `.claude/commands/compagnon/propose.md` and
`.claude/commands/compagnon/explore.md`: today's rendered skills with their
`name:` line removed, `license` and `metadata` (version, checksum) kept.
Every run was `claude -p … --output-format stream-json`, in the default
permission mode, inside a cloud session's container, in a folder never
trusted.

| Check | Result | Evidence |
|---|---|---|
| (a) `/compagnon:propose` is listed and runs | pass | the session's `init` event lists `slash_commands: ["compagnon:explore", "compagnon:propose"]`; the prompt `/compagnon:explore should we cache the search results…` ran the explore workflow to its recommendation |
| (b) Claude starts the command on its own | pass, 2 of 2 | the plain request "let's explore an idea before planning anything: should we cache the search results?" made Claude call the `Skill` tool with `compagnon:explore` first, in both runs |
| (c) `allowed-tools` is honoured | pass | control: with no command, `compagnon status --json` was denied (`permission_denials`); through `/compagnon:propose`, `compagnon roles --at plan.understand --json` ran with no denial |
| (d) `license` and `metadata` accepted | pass | both files load and are listed with those keys present |

## What these runs cover, and what they do not

- **`claude -p`**: covered directly.
- **Cloud session**: approximated at first — the runs were in a cloud session's
  container and a folder never trusted, which is the condition that
  rules out a plugin folder; the claude.ai interface itself was not
  driven. Cloud sessions load a repository's `.claude/commands/` as part
  of the clone (Claude Code documentation, "What carries over from your
  setup").
- **Interactive terminal**: the `/` menu was not opened by hand; the
  `slash_commands` list of the `init` event is the registry it shows.

**Cloud session, confirmed directly** (task 6.1): when `compagnon update`
wrote this repository's `.claude/commands/compagnon/*.md`, the cloud
session running the change listed `compagnon:apply`, `compagnon:propose`,
`compagnon:explore` and the five others among its available commands,
each with its description, in the middle of the session. The owner can
still confirm the interactive terminal by typing `/compagnon:`.

No check failed: the change goes on.
