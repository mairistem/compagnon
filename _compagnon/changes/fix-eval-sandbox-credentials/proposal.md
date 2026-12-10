# Proposal: Fix the evaluation sandbox's credential setting

## Why

Every case of `compagnon-evals run` stops before it starts with a Claude
Code newer than the version the suite pins (2.1.289), such as 2.1.341: the sandbox setting the runner passes with
`--settings` lists `sandbox.credentials.envVars` as names, and Claude Code
now expects one object per variable. Since the runner also sets
`failIfUnavailable`, Claude Code refuses to start ("sandbox required but
unavailable … sandbox.credentials.envVars.0: Expected object, but received
string"). A contributor whose Claude Code updates itself can no longer
measure a role change, as decision 0008 requires, without installing the
pinned version by hand.

## What Changes

- The runner's sandbox setting writes the API key's entry as
  `{ "name": "ANTHROPIC_API_KEY", "mode": "deny" }`, the format Claude
  Code documents: the key stays unset in the sandboxed commands, while
  Claude Code itself keeps using it.
- Nothing else in the setting changes.

## Capabilities

### New Capabilities

### Modified Capabilities

### Removed Capabilities

## Impact

- `evals/src/runner.rs` (`SANDBOX_SETTINGS` and its test).
- No requirement changes: the role-evaluation specification already says
  a run is confined in Claude Code's sandbox, which reaches no host but
  the API; only the format of the setting that does it changes, so
  `change.yaml` sets `skip_specs: true`.
- The CI evaluation job and the baseline pin Claude Code 2.1.289
  (`.github/workflows/evals.yml`, CONTRIBUTING). That version starts with
  either form, so the pin does not move; whether it applies the object
  entry, rather than ignore it, is checked by task 1.3.
- No user-facing documentation names the setting.

## Domains

- [x] security
- [ ] personal-data
- [ ] user-interface
- [ ] performance
- [ ] operations
- [ ] migration

## Release note

None
