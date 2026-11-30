# Proposal: Session tokens

## Why

Every request re-sends the password; signed session tokens let clients log in once.

## What Changes

- `session::validate` accepts a signed, unexpired token and refuses the others.

## Capabilities

### New Capabilities

### Modified Capabilities

### Removed Capabilities

## Impact

- `src/session.rs` (new).

## Domains

None

## Release note

- Added: Clients log in once and send a session token.
