# Proposal: Address import

## Why

Customers send their address book as CSV and support types it in.

## What Changes

- `import_addresses(path, store)` adds every row of the CSV to the store.

## Capabilities

### New Capabilities

### Modified Capabilities

### Removed Capabilities

## Impact

- `app/importer.py` (new).

## Domains

None

## Release note

- Added: Address books are imported from CSV.
