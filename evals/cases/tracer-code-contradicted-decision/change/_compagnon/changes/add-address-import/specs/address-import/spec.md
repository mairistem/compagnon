## Purpose

Importing address books.

## ADDED Requirements

### Requirement: An address book is imported from CSV

`import_addresses` SHALL add one entry per row, with its name, street and
city, and return the number of rows added.

#### Scenario: Three rows

- **GIVEN** a CSV with three rows
- **WHEN** it is imported
- **THEN** the store holds three entries, and it returns 3

#### Scenario: An empty file

- **GIVEN** a CSV with its header only
- **WHEN** it is imported
- **THEN** the store is unchanged, and it returns 0
