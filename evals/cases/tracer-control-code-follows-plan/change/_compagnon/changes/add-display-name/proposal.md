# Proposal: Display names

## Why

Other users only see logins, which are often cryptic.

## What Changes

- `User::display_name` returns the display name, or the login when none is set.

## Capabilities

### New Capabilities

### Modified Capabilities

### Removed Capabilities

## Impact

- `src/user.rs`.

## Domains

None

## Release note

- Added: Users are shown by their display name.
