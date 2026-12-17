## Purpose

How users are shown to each other.

## ADDED Requirements

### Requirement: A user is shown by their display name

`User::display_name` SHALL return the user's display name, or their login
when they set none.

#### Scenario: A set name

- **GIVEN** a user with the display name "Ada L."
- **WHEN** their display name is asked
- **THEN** it is "Ada L."

#### Scenario: No name set

- **GIVEN** a user with the login "ada" and no display name
- **WHEN** their display name is asked
- **THEN** it is "ada"
