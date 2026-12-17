## MODIFIED Requirements

### Requirement: The documentation names GitHub only

No chapter of either edition, README or home page SHALL name GitLab:
approving a plan, continuous integration and every example are described
on GitHub. The command-line and JSON-output reference chapters are no
exception: where a command reads or reports a CI configuration of another
service, they describe it without naming the service or its file.

#### Scenario: GitLab is not named

- **GIVEN** every chapter of both editions, `reference/cli.md` and
  `reference/json-output.md` included, both READMEs and both home pages
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** none holds "GitLab"

#### Scenario: A chapter naming GitLab is caught

- **GIVEN** an approval guide that says "on GitHub or GitLab"
- **WHEN** the check runs on it
- **THEN** it fails naming the guide

#### Scenario: A reference chapter naming GitLab is caught

- **GIVEN** the command-line reference saying that `compagnon migrate`
  lists "a `.gitlab-ci.yml`"
- **WHEN** the check runs on it
- **THEN** it reports the line naming `.gitlab-ci.yml`
