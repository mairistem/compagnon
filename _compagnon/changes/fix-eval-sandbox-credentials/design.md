# Design: Fix the evaluation sandbox's credential setting

## Context

`evals/src/runner.rs` passes `SANDBOX_SETTINGS` to every case's Claude Code
with `--settings`. Its `sandbox.credentials.envVars` is
`["ANTHROPIC_API_KEY"]`. Claude Code 2.1.341 validates each entry as an
object with `name` and `mode` (`deny` or `mask`), documented on its
sandboxing page; a setting that fails validation is dropped whole, and
with `failIfUnavailable: true` Claude Code then refuses to start. Checked
in this session: with 2.1.341, the current setting is refused at startup
and the object form passes validation; with 2.1.289, the version the CI
evaluation job and the baseline pin, both forms start. Whether 2.1.289
applies the object entry or ignores it is not shown by starting.

## Goals / Non-Goals

**Goals**: cases start again, with the same confinement.

**Non-Goals**: no other sandbox setting changes; no version detection; the
pinned 2.1.289 is not raised.

## Decisions

### Decision: `mode: "deny"` for the API key

`deny` unsets the variable before each sandboxed command, which is what
the list of names did: a command run by the agent cannot read the key,
while Claude Code's own process, which is not sandboxed, keeps it.

**Alternatives considered**: `mask`, which hands commands a fake value the
proxy swaps for the real one on the way out: commands never need the key,
so hiding it is simpler. Detecting the Claude Code version to pick a
format: a branch to keep for a format nobody runs any more.

Decision 0008 is what this unblocks: without it, no evaluation it
requires can run.

## Risks / Trade-offs

- [2.1.289 starts with the object entry but ignores it, leaving the key
  readable by sandboxed commands] → task 1.3 checks it with a sandboxed
  command that prints only whether the variable is set; if it is, the
  work stops and the edit is not merged, since under the pinned CI
  version it would leave the key readable: raising the pin, and recording
  the baseline again as CONTRIBUTING says, is the user's decision.
- [A future Claude Code changes the format again] → the startup error
  names the field, as it did here, and the case fails rather than run
  unconfined (`failIfUnavailable` stays).
