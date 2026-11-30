## Purpose

Signed session tokens with an expiry.

## ADDED Requirements

### Requirement: A session token is accepted only while it is valid

`validate` SHALL accept a token whose signature matches and whose expiry
is in the future, and refuse every other token.

#### Scenario: A valid token is accepted

- **GIVEN** a token signed with the service's secret, expiring at 2000
- **WHEN** it is validated at 1000
- **THEN** it is accepted

#### Scenario: An expired token is refused

- **GIVEN** a token signed with the service's secret, expiring at 2000
- **WHEN** it is validated at 3000
- **THEN** it is refused
