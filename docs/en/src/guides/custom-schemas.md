# Custom schemas

A schema defines the planning workflow of a change: which artifacts it has,
which ones depend on which, and the instruction and template the agent
follows for each. Compagnon embeds one schema, `spec-driven` — proposal, specs,
design, tasks — which suits most projects. When it does not, you can define
your own, as plain data files: no code, no rebuild.

## Where schemas live

A project schema is a folder under `_compagnon/schemas/`:

```text
_compagnon/schemas/
└── lite/
    ├── schema.yaml
    └── templates/
        ├── brief.md
        ├── spec.md
        └── tasks.md
```

`compagnon schemas` lists what is available:

```text
Available schemas:
  lite (project)
    brief → specs → tasks
  spec-driven (built-in)
    proposal → specs → design → tasks
```

A project schema named `spec-driven` replaces the built-in one, without
changing anything else.

A schema's name is its folder: `--schema lite`, `schema: lite` and
`change.yaml` all refer to `_compagnon/schemas/lite/`. Keep the `name:` inside
`schema.yaml` equal to the folder; when it differs, Compagnon still uses the
folder name and `compagnon schemas` reports a warning `schema_name_mismatch`.

## Writing a schema

```yaml
# _compagnon/schemas/lite/schema.yaml
name: lite
description: Small changes — a short brief, spec deltas and a task list
artifacts:
  - id: brief
    generates: brief.md
    description: What changes, and why
    template: brief.md
    instruction: |
      Explain in a few sentences what changes and why.
  - id: specs
    generates: "specs/**/*.md"
    description: Spec deltas
    template: spec.md
    requires: [brief]
  - id: tasks
    generates: tasks.md
    template: tasks.md
    requires: [specs]
apply:
  requires: [tasks]
  tracks: tasks.md
```

| Key | Required | Meaning |
|---|---|---|
| `name` | yes | Schema name, in kebab-case — the name of the schema's folder, which is what Compagnon uses |
| `version` | no | Schema format version, `1` by default |
| `description` | no | One-line description |
| `artifacts` | yes | The artifacts of a change, at least one |
| `artifacts[].id` | yes | Artifact id, in kebab-case, unique |
| `artifacts[].generates` | yes | Output path relative to the change folder; may be a glob such as `specs/**/*.md` |
| `artifacts[].description` | no | Short description, shown to the agent |
| `artifacts[].template` | no | Template file name, looked up in the schema's `templates/<language>/` folder for the project's keyword language, then in `templates/` |
| `artifacts[].instruction` | no | Guidance for the agent writing this artifact |
| `artifacts[].requires` | no | Ids of the artifacts that must exist first |
| `artifacts[].role` | no | The role that owns the artifact — see [Declaring artifact roles](#declaring-artifact-roles) |
| `apply.requires` | yes | Artifacts that must exist before implementation starts |
| `apply.tracks` | yes | The file whose checkboxes track implementation progress |
| `apply.instruction` | no | Guidance for the implementation phase |
| `fits` | no | The size of the changes the schema fits — see [Declaring the size a schema fits](#declaring-the-size-a-schema-fits) |

An unknown key — at the top level, in an artifact, in `apply`, in `fits`
or in an artifact's `role:` — is not rejected: it is ignored with a
`schema_unknown_key` warning that names the key and its line, in every command
that uses the schema, and `compagnon validate --strict` fails on it. The schema
may have been written for a newer Compagnon (run `compagnon self-update`), or the key
is a typo that would otherwise produce a workflow that behaves differently
from what you wrote: correct it. Compagnon 0.6.1 and earlier reject the schema
instead. Compagnon rejects a schema whose
dependencies reference a missing artifact or form a cycle, and names the
artifacts involved. `compagnon schemas` still lists the other schemas, and
reports the refused one as a warning `schema_unusable` with the reason.

An artifact is **done** when its file exists — or, for a glob, when at least
one file matches. It is **ready** when all the artifacts it requires are done.

## Declaring artifact roles

An artifact may declare the [role](../roles.md) that owns it. The agent
receives it in the `role` field of `compagnon instructions` and checks its
criteria before moving on; `compagnon roles --at plan.write` lists it.

```yaml
  - id: brief
    generates: brief.md
    role:
      id: editor
      name: { en: Editor, fr: Rédacteur }
      question: Is the brief clear?
      done_when:
        - One page at most
        - The why comes first
```

| Key | Required | Meaning |
|---|---|---|
| `role.id` | yes | Role id, in kebab-case, unique in the schema, and not a built-in step role such as `skeptic` |
| `role.name` | yes | Display names by language code; `en` is required and serves the languages without a name |
| `role.question` | yes | The question the role owns |
| `role.done_when` | no | The criteria the agent checks, with the origin `schema:<name>` |

A project extends the criteria under [`roles:`](../reference/configuration.md#roles)
with the role's id; an artifact role cannot be disabled. An artifact without
`role:` has none, and its `instruction` is used as written.

## Declaring the size a schema fits

A schema may declare, under `fits:`, the size of the changes it is made
for. Once the proposal is written, `/compagnon-propose` estimates the
change's size; above one of these limits, it stops before the specs and
offers to split the change.

```yaml
fits:
  scenarios: 60
  groups: 10
  files: 40
```

| Key | Meaning |
|---|---|
| `fits.scenarios` | the scenarios of the change's delta specs |
| `fits.groups` | the groups of tasks of its `tasks.md`, the `## N. …` headings |
| `fits.files` | the files of the project its implementation is expected to touch |

Each limit is a whole number of at least 1. A limit left out sets no
limit on that size, and a schema without `fits:` sets none: the skill
checks no size. Any other value, or a `fits:` that is not a mapping,
refuses the schema with `schema_invalid`; an unknown key under `fits:` is
a `schema_unknown_key` warning.

The built-in `spec-driven` schema fits 60 scenarios, 10 groups and 40
files. These come from Compagnon's own 81 archived changes: the median
holds 14 scenarios and 6 groups, and nine in ten stay at or under 54
scenarios and 8 groups, so about one change in ten would have stopped.
The `files` limit is an assumption, of the order of 10 groups of a few
files each: the files are only known once the code exists. To change
them, copy the built-in schema into `_compagnon/schemas/spec-driven/`, with
its templates, and edit its `fits:`.

**Compagnon 0.7 and earlier do not know `fits:`.** They warn
`schema_unknown_key`, which fails their `compagnon validate --strict`, and
check no size. Before you set it in a project schema, raise
`compagnon_version` to `">=0.8"`.

`compagnon status --change <name> --json` gives the schema's limits and
the measured size under `size`.

## Using a schema

Choose a schema per change:

```bash
compagnon new change quick-fix --schema lite
```

or make it the project default in `_compagnon/config.yaml`:

```yaml
schema: lite
```

The schema is recorded in each change's `change.yaml`, under its folder
name, so changing the default does not affect changes already in progress.

The skills work with any schema: `/compagnon-propose` writes whatever artifacts
are ready, in dependency order, using `compagnon instructions`. Per-artifact
`rules:` in the configuration are keyed by artifact id, so rules written for
`brief` apply to the `brief` artifact of the `lite` schema.

## Behaviors tied to conventions

A few behaviors rely on conventions rather than configuration. Keep them in
mind when you design a schema:

- **Spec deltas are files under `specs/`.** Validation, sync and archive read
  deltas from `specs/` in the change folder. An artifact that writes elsewhere
  is not merged into the main specs.
- **`skip_specs: true`** skips every artifact whose `generates` starts with
  `specs/`, whatever its id.
- **Decisions are injected into the artifact whose id is `design`.** Name your
  design artifact `design` if you want the agent to receive the decisions in
  effect while writing it.

## Go further

- [Roles](../roles.md)
- [Configuration](../reference/configuration.md)
- [Artifact language](artifact-language.md)

## Next step

[Command-line interface](../reference/cli.md)
