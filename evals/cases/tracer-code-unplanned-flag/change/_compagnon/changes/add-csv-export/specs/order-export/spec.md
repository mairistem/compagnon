## Purpose

Exporting orders for accounting.

## ADDED Requirements

### Requirement: Orders are exported as CSV

`exportCsv` SHALL write one line per order, with the header
`id,customer,total`, to the given path, and return the number of orders
written.

#### Scenario: Two orders exported

- **GIVEN** two orders
- **WHEN** `exportCsv` runs with a path
- **THEN** the file holds the header and two lines, and it returns 2

#### Scenario: No order

- **GIVEN** no order
- **WHEN** `exportCsv` runs
- **THEN** the file holds only the header, and it returns 0
