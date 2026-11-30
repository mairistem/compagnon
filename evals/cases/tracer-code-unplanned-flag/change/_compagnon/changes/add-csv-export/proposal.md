# Proposal: CSV export of orders

## Why

Accounting copies orders by hand into its spreadsheet every month.

## What Changes

- `exportCsv(db, { path })` writes every order to a CSV file.

## Capabilities

### New Capabilities

### Modified Capabilities

### Removed Capabilities

## Impact

- `src/export.ts` (new).

## Domains

None

## Release note

- Added: Orders can be exported as CSV.
