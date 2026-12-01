## MODIFIED Requirements

### Requirement: The documentation's diagrams are accessible in every rendering

The documentation SHALL hold these sixteen diagrams, in both editions:

| Diagram | Where |
|---|---|
| The workflow (ask, plan, approve, build, file away) | `introduction.md`, `workflow.md`, home pages |
| Installing: install, set up the project, first request | `installation.md` |
| Asking Claude: your words, the skill Claude picks, what it does | `skills.md` |
| Building and filing away: tasks done one by one, review, archive | `guides/build-and-file.md` |
| From a Jira ticket to a plan | `guides/mcp.md`, home pages |
| The reading tunnel (its five steps) | `introduction.md` |
| Inside a plan (proposal, specs, design, tasks) | `guides/review-a-plan.md`, home pages |
| A change's folder, from start to archive | `quickstart.md` |
| How a plan is built (the steps of `/compagnon-propose`) | `workflow.md` |
| The project's records (specs, decisions, changes) and a delta merging | `concepts.md` |
| The life of a decision | `guides/decisions.md` |
| The life of a review finding | `guides/review-record.md` |
| Who reviews when (steps and roles) | `roles.md` |
| Approving a plan on GitHub | `guides/approve-a-plan.md` |
| Inherited sources | `guides/inherited-sources.md` |
| The crate graph | `architecture.md` |

Each diagram, in
a chapter or on a home page, MUST be an inline `<svg>` inside a
`<figure>` with `role="img"` and an `aria-label` in the page's language
naming every step or node in reading order (for example "Five steps: you
ask, Claude plans, you approve, Claude builds, the change is filed
away"), followed by a `<figcaption>`; it MUST reference no external file, draw
its text as text (no outlined letters), and take its colors from the
Mairistem palette through CSS custom properties, so that it reads in the
light and dark themes of the books, of the home pages and of the offline
manual. In both themes, its text MUST reach a contrast of at least 4.5:1
against the fill it sits on, and its lines and arrows at least 3:1
against the page background. Every word of the French diagrams is
French.

Each diagram MUST be drawn in the isometric style of the Mairistem
illustrations, as the approved mockup shows it: a 30° axonometric view
over a background grid, volumes with light faces (dark in the dark theme)
and an outline, colored faces in the Mairistem palette, small capital
labels set along the slanted edges, and a flat drop shadow. What a check
can observe is required of every diagram: its `<svg>` declares a grid
`<pattern>` whose id starts with `dg-`, and draws at least one face in
the isometric projection (a `matrix(0.866 …)` transform). It MUST belong
to the one of four families that fits what it shows, and declare it on
its `<svg>` as the class `iso` followed by the family: `stack` (slabs piled up, for
layers and dependencies), `rails` (colored rails with round markers and
rounded pills, for flows and life cycles), `tiles` (tiles laid on the
floor, for ordered steps) or `files` (folders and files in volume, for a
plan and a folder). The steps that are yours stay coral, Claude's stay
navy blue, and what is kept for later stays neutral. A color, or a
filled or hollow marker, that carries meaning MUST also be said in words
in the diagram and in its `aria-label`; otherwise it is decoration. A
label drawn on a colored face MUST use the text color made for that face.
A diagram MUST hold
no gradient, no blur and no `filter`: its shadow is a flat shape. The
contrast requirement above applies to every color the style adds that
carries meaning — the faces, the accent colors, the rails and the
outlines — in both themes; the grid and the shadow are decoration, carry
no meaning, and are exempt from it.

#### Scenario: Every diagram has a text alternative and no external file

- **GIVEN** every chapter of both editions and both home pages
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** each diagram `<svg>` sits in a `<figure>`, carries
  `role="img"` and a non-empty `aria-label`, and is followed by a
  `<figcaption>`
- **AND** none holds `href` or `src` to another file

#### Scenario: A diagram without alternative is caught

- **GIVEN** a chapter holding an `<svg>` with no `aria-label`, and a
  home page whose diagram has no `aria-label`
- **WHEN** the check runs on them
- **THEN** each fails naming its page

#### Scenario: Every diagram color pair is contrasted enough

- **GIVEN** the diagram colors defined for the light and dark themes of
  the books, of the home pages and of the offline manual
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** every text color reaches 4.5:1 against the fill it is drawn
  on, and every line color 3:1 against the page background
- **AND** a pair below its threshold fails naming the theme and the two
  colors

#### Scenario: The offline manual draws the diagrams in both themes

- **WHEN** the user runs `compagnon docs --write manual.html`
- **THEN** `manual.html` holds the workflow diagram's `<svg role="img"`
  inline, unescaped
- **AND** its styles define the diagram colors for the light scheme and
  for `prefers-color-scheme: dark`

#### Scenario: Every diagram is drawn in an isometric family

- **GIVEN** every chapter of both editions and both home pages
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** each `<svg>` of a `<figure class="diagram">` carries the class
  `iso` and one of `stack`, `rails`, `tiles` or `files`, declares a grid
  `<pattern>` with a `dg-` id, and draws a face with a `matrix(0.866 …)`
  transform
- **AND** a label on a coral, yellow or green face uses the text color of
  the accents, and one on a navy face the text color of the navy face
- **AND** none holds `gradient`, `blur` or `filter`
- **AND** the data charts of the reliability chapter, which are not
  diagrams, are not concerned

#### Scenario: A flat or unclassed diagram is caught

- **GIVEN** a chapter whose diagram `<svg>` carries no `iso` class, a
  chapter whose diagram is classed `iso tiles` but draws no isometric
  face, a navy face holding a label in the ink color, and a home page
  whose diagram holds a `<linearGradient>`
- **WHEN** the check runs on them
- **THEN** each fails naming its page and the diagram

#### Scenario: The colors of the faces and accents are contrasted enough

- **GIVEN** the diagram colors defined for the light and dark themes of
  the books, of the home pages and of the offline manual
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** the text drawn on a light face, on a side face and on each
  accent face (coral, navy, yellow, green) reaches 4.5:1
- **AND** the outlines and the rails reach 3:1 against the page
  background, while the grid, which is decoration, is not checked
- **AND** a theme of one of these sources that does not define one of the
  diagram colors, the grid and the shadow included, fails naming the
  source, the theme and the color

## ADDED Requirements

### Requirement: The isometric diagrams are approved on a mockup before they are applied

Before any diagram of the documentation is redrawn, the isometric style
SHALL be shown to the user as a standalone mockup page: one diagram of
each of the four families (`stack`, `rails`, `tiles`, `files`), each in
the light and the dark theme, drawn with the color tokens the books will
use. The sixteen diagrams MUST be redrawn only once the user has approved
the mockup, and following it.

#### Scenario: The mockup shows every family in both themes

- **GIVEN** the change's mockup page
- **WHEN** the user opens it
- **THEN** it shows four diagrams, one per family, each in light and dark
- **AND** the user approves it, or asks for corrections, before any
  chapter is touched

#### Scenario: A diagram redrawn before approval is not committed

- **GIVEN** a chapter whose diagram was redrawn while the mockup is not
  yet approved
- **WHEN** the change is reviewed
- **THEN** the redrawn diagram is not committed until the mockup is
  approved and the diagram follows it
