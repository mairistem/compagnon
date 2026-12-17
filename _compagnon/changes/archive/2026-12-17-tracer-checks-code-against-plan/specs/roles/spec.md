## ADDED Requirements

### Requirement: A built-in role may carry criteria per step

A built-in role file's `done_when` SHALL be either a list, whose criteria
apply at every step the role serves, or a mapping from a step the role
serves to its list of criteria. With a mapping, `compagnon roles --at
<step>` SHALL serve only that step's criteria, and without `--at` the
criteria of the role's first step. A step of the mapping the role does
not serve MUST make the role file fail to load, naming the role and the
step; a step the role serves and the mapping omits has no built-in
criteria. A project's `done_when:` entries SHALL still be added after the
built-in criteria at every step the role serves.

The `tracer` SHALL carry criteria per step. At `plan.trace`, its criteria
are those it had before this requirement. At `code.review`, its criteria
SHALL ask that every scenario of the change's delta specs is implemented
and covered by the test its task names; that the code the change adds or
modifies does no observable thing the specs, the design or the tasks do
not ask for; that no accepted decision of `_compagnon/decisions/` is
contradicted by the code; and that the documentation the plan's tasks
announce is updated. The tracer carries no knowledge: what it reads and
how it locates a finding at `code.review` are in those criteria and in
the `apply` skill.

#### Scenario: The tracer's criteria at each step

- **GIVEN** a project with no `roles:` key and a change `add-auth`
- **WHEN** the user runs `compagnon roles --at code.review --change
  add-auth --json`
- **THEN** `roles` holds `tracer` with `at: "code.review"`, whose
  `doneWhen` names the delta specs' scenarios and the accepted decisions
- **AND** with `--at plan.trace`, its `doneWhen` is the plan criteria and
  names no decision

#### Scenario: A project's extra criterion applies at both steps

- **GIVEN** a configuration where `tracer` has `done_when:` with the entry
  `Every API change is in the changelog`
- **WHEN** the user runs `compagnon roles --at code.review --json`, then
  `--at plan.trace`
- **THEN** both `tracer` entries end with that criterion, with the origin
  `project`

#### Scenario: Without a step, the first step's criteria

- **WHEN** the user runs `compagnon roles --json`
- **THEN** the `tracer` entry has `at: "plan.trace"` and its `doneWhen` is
  the `plan.trace` criteria

#### Scenario: A step the mapping omits

- **GIVEN** a built-in role file serving `plan.challenge` and
  `code.review` whose `done_when` mapping has only `plan.challenge`, and
  a configuration giving that role the extra criterion `Name the owner`
- **WHEN** the role's criteria are resolved at `code.review`
- **THEN** they hold only `Name the owner`, with the origin `project`

#### Scenario: A role file naming a step it does not serve

- **GIVEN** a built-in role file with `at: plan.trace` whose `done_when`
  mapping has a `code.review` key
- **WHEN** the role catalog is loaded
- **THEN** loading fails with a message naming the role and `code.review`

## MODIFIED Requirements

### Requirement: Compagnon knows a catalog of roles bound to workflow steps

Compagnon SHALL know a catalog of roles. Each role has an id, a display name in
English and in French, the question it owns, its "done when" criteria, and
the workflow step or steps it serves. The steps, in workflow order, are
`plan.understand`, `plan.investigate`, `plan.write`, `plan.trace`,
`plan.challenge`, `code.implement` and `code.review`.

The catalog is made of:

- the built-in step roles, embedded in Compagnon: `analyst`
  (`plan.understand`), `investigator` (`plan.investigate`), `tracer`
  (`plan.trace` and `code.review`), `skeptic` (`plan.challenge`), `developer`
  (`code.implement`) and `newcomer` (`code.review`);
- the built-in experts, embedded in Compagnon, each at `plan.challenge` and
  `code.review`: `security`, `privacy`, `accessibility`, `performance`,
  `ops` and `migration`;
- the artifact roles declared by the schema in use, all at `plan.write`:
  with the default `spec-driven` schema, `product` (`proposal`), `qa`
  (`specs`), `architect` (`design`) and `lead` (`tasks`).

Listing the catalog orders the roles by their first step, then by catalog
order.

The display names are: Analyst / Analyste, Investigator / Enquêteur,
Product owner / Product owner, QA analyst / Analyste QA, Architect /
Architecte, Tech lead / Tech lead, Tracer / Contrôleur de traçabilité,
Skeptic / Contradicteur, Security / Sécurité, Privacy / Données
personnelles, Accessibility / Accessibilité, Performance / Performance,
Operations / Exploitation, Migration / Migration, Developer /
Développeur, Newcomer / Nouvel arrivant. The experts are active
`on_domain` by default, every other role `always`. Artifact roles, the
`analyst` and the `developer` cannot be disabled.

#### Scenario: The default catalog

- **GIVEN** a project using the `spec-driven` schema and no `roles:` key
- **WHEN** the user runs `compagnon roles --json`
- **THEN** `roles` lists `analyst`, `investigator`, `product`, `qa`,
  `architect`, `lead`, `tracer`, `skeptic`, `security`, `privacy`,
  `accessibility`, `performance`, `ops`, `migration`, `developer` and
  `newcomer`, in that order
- **AND** the experts have `when: "on_domain"`, every other role
  `when: "always"`
- **AND** `analyst`, `product`, `qa`, `architect`, `lead` and `developer`
  have `disableable: false`

#### Scenario: A custom schema without roles

- **GIVEN** a project whose schema declares no artifact role
- **WHEN** the user runs `compagnon roles --json`
- **THEN** `roles` lists only the six built-in step roles and the six
  experts

### Requirement: `compagnon roles` serves the roles of a step

`compagnon roles [--at <step>] [--change <name>] [--knowledge] [--all-stacks]
[--json]` SHALL resolve the roles against the change's schema, its
`change.yaml` and the domains of its proposal with `--change`, otherwise
against the configured schema and the project configuration alone. With
`--at`, it SHALL list the roles active at that step; without it, every
role of the catalog with its activation. It reads files, writes none, and
exits with code 0.

With `--json`, the document SHALL carry `changeName` (`null` without
`--change`), `schemaName`, `at` (`null` without `--at`), `language`,
`stacks`, `diff`, `suggestions`, `roles`, `disabled` and `status`. `diff` and
`suggestions` are defined by the `domain-suggestions` capability. Each
role SHALL carry `id`, `name` (its display name in the configured
`language`, English when the role has none in that language), `kind`
(`step` or `artifact`), `at` (the step asked with `--at`, otherwise the
role's first step), `steps` (every step the role serves, in workflow
order), `artifact` (the artifact id of an artifact role, `null`
otherwise), `domains` (the domains that activate it, empty for a role bound
to none), `question`, `when` (`always`, `never` or `on_domain`),
`whenOrigin` (`default`, `project` or `change`), `activatedBy`,
`disableable`, `knowledge`, and `doneWhen`, a list of criteria each with
its `origin` (`built-in`, `schema:<name>` or `project`) and its `text`;
for a role whose criteria differ by step, `doneWhen` holds the criteria
of the step in `at`.

With `--at`, `disabled` SHALL list, in workflow order, the roles that
serve the step and whose activation, once the project's and then the
change's settings are applied, is `never`, each with `id`, `name` and
`whenOrigin` (`project` or `change`, the file whose setting won), so that a
skill writes `Disabled by configuration.` for them without a second call;
it is empty without `--at`, and an `on_domain` role whose domain is not
ticked is not listed: it is inactive, not disabled.

`activatedBy` SHALL say why an active role is active: `always` for the
default activation, `project` or `change` when that file set `always`, and
`domain:<name>` for an `on_domain` role, naming its first domain the
proposal ticks. It is `null` for an inactive role. `knowledge` SHALL be the
role's knowledge text for an active role that has one, its `By stack`
part filtered as `stacks.filter` says, and `null` otherwise.

Without `--json`, with `--at`, it SHALL print each active role's id and
name, its question, and its criteria each prefixed with its origin in
parentheses — or a line saying no role is active at that step — then a
line naming the roles disabled at the step with the origin of the
setting, when there are any, and, with
`--knowledge`, the stacks the knowledge is filtered for and each role's
knowledge after its criteria. Without `--at`, it SHALL print one line per
role: id, name, step or artifact, and activation with its origin when not
the default, marking the roles that cannot be disabled.

An `--at` that is not one of the steps SHALL fail with `unknown_step`,
naming the valid steps. With `--json`, a failure keeps the document's
shape, with `roles`, `disabled` and `suggestions` empty and `stacks` and
`diff` `null`.

#### Scenario: The roles of a step, as JSON

- **GIVEN** a project with no `roles:` key and a change `add-auth`
- **WHEN** the user runs `compagnon roles --at plan.trace --change add-auth
  --json`
- **THEN** `roles` holds one entry, `tracer`, with `kind: "step"`,
  `at: "plan.trace"`, `steps: ["plan.trace", "code.review"]`, `artifact: null`,
  `domains: []`, `when: "always"`, `whenOrigin: "default"`,
  `activatedBy: "always"`, `knowledge: null` and its criteria with the
  origin `built-in`

#### Scenario: Artifact roles at `plan.write`

- **WHEN** the user runs `compagnon roles --at plan.write --json`
- **THEN** `roles` holds `product`, `qa`, `architect` and `lead`, with
  `artifact` `proposal`, `specs`, `design` and `tasks`, and criteria with
  the origin `schema:spec-driven`

#### Scenario: Display names follow the configured language

- **GIVEN** a configuration with `language: fr`
- **WHEN** the user runs `compagnon roles --at plan.challenge --json`
- **THEN** the `skeptic` entry has `name: "Contradicteur"`
- **AND** with `language: de`, it has `name: "Skeptic"`

#### Scenario: An unknown step

- **WHEN** the user runs `compagnon roles --at plan.review --json`
- **THEN** the exit code is 1 and `status[0].code` is `unknown_step`
- **AND** its message lists the valid steps, `roles`, `disabled` and
  `suggestions` are empty, and `stacks` and `diff` are `null`

#### Scenario: Human output of every role

- **GIVEN** a configuration with `roles: { newcomer: never }`
- **WHEN** the user runs `compagnon roles`
- **THEN** it prints one line per role, the `newcomer` line saying `never`
  and `project`, the `security` line saying `on_domain`, and the `product`
  line saying it cannot be disabled

#### Scenario: Knowledge in the human output

- **GIVEN** a change `add-auth` whose proposal ticks `security`
- **WHEN** the user runs `compagnon roles --at code.review --change add-auth`
- **THEN** it prints the criteria of `newcomer` and `security` without
  their knowledge
- **AND** with `--knowledge`, it also prints the stacks detected and the
  knowledge of each

#### Scenario: The roles disabled at a step

- **GIVEN** a project whose configuration sets `newcomer: never` and a
  change `add-auth` whose proposal ticks `security`
- **WHEN** the user runs `compagnon roles --at code.review --change add-auth
  --json`
- **THEN** `roles` holds `security` and not `newcomer`, and `disabled`
  holds one entry, `newcomer`, with `whenOrigin: "project"`
- **AND** without `--json`, the output names `newcomer` as disabled by
  the project's configuration

#### Scenario: A change turns a role back on

- **GIVEN** a configuration with `newcomer: never` and a change whose
  `change.yaml` sets `newcomer: always`
- **WHEN** the user runs `compagnon roles --at code.review --change <change>
  --json`
- **THEN** `newcomer` is in `roles` and not in `disabled`

#### Scenario: An inactive expert is not disabled

- **GIVEN** a change whose proposal ticks no domain
- **WHEN** the user runs `compagnon roles --at code.review --change <change>
  --json`
- **THEN** `disabled` does not list `security`
