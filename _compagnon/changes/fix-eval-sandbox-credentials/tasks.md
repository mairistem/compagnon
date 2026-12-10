# Tasks

## 1. The setting

- [ ] 1.1 In `evals/src/runner.rs`, write `sandbox.credentials.envVars` in `SANDBOX_SETTINGS` as `[{"name":"ANTHROPIC_API_KEY","mode":"deny"}]`, and update the runner's test that reads the setting back to expect that entry. Verified by `cargo test -p compagnon-evals` passing
- [ ] 1.2 Check that the setting starts, without a model call, with the current Claude Code (2.1.341) and the pinned one (2.1.289, from `npm install @anthropic-ai/claude-code@2.1.289` in a scratch directory): `claude -p x --settings "<SANDBOX_SETTINGS>" --model no-such-model` reports no sandbox validation error with either, while the old setting is refused by 2.1.341. Verified by the commands' outputs, a manual check since the unit tests do not run Claude Code
- [ ] 1.3 Check that each version applies the entry: with a dummy `ANTHROPIC_API_KEY` in the environment, a sandboxed shell command run under the setting reports the variable as unset. Verified by its output with 2.1.289 and 2.1.341, a manual check that needs a model call (a few cents, asked to the user first); if 2.1.289 leaves it set, stop and report: raising the pin is a decision for the user
