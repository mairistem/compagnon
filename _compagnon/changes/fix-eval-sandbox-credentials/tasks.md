# Tasks

## 1. The setting

- [ ] 1.1 In `evals/src/runner.rs`, write `sandbox.credentials.envVars` in `SANDBOX_SETTINGS` as `[{"name":"ANTHROPIC_API_KEY","mode":"deny"}]`, and update the runner's test that reads the setting back to expect that entry. Verified by `cargo test -p compagnon-evals` passing
- [ ] 1.2 Check that the setting starts, without a model call, with the current Claude Code (2.1.341) and the pinned one (2.1.289, from `npm install @anthropic-ai/claude-code@2.1.289` in a scratch directory): `claude -p x --settings "<SANDBOX_SETTINGS>" --model no-such-model` reports no sandbox validation error with either, while the old setting is refused by 2.1.341. Verified by the commands' outputs, a manual check since the unit tests do not run Claude Code
- [ ] 1.3 Check that each version applies the entry: with the real `ANTHROPIC_API_KEY` in the environment, `claude -p 'Run this shell command and repeat its output: echo "key:${ANTHROPIC_API_KEY:+set}"' --settings "<SANDBOX_SETTINGS>"` prints `key:` and never `key:set`; the command prints only whether the variable is set, never its value. Verified by its output with 2.1.289 and 2.1.341, a manual check that needs a model call (a few cents, asked to the user first, and run where the key is available); if 2.1.289 prints `key:set`, stop and report without merging: raising the pin is a decision for the user
