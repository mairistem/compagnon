## MODIFIED Requirements

### Requirement: The documentation's diagrams are accessible in every rendering

The documentation SHALL hold these seventeen diagrams, in both editions:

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
| The training: its chapters along the five steps | `training.md` |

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

Each diagram — each `<svg>` in a `<figure class="diagram">`; the charts
of `reliability.md` keep their own style — SHALL be drawn in the
training videos' style, as the
approved mockup (option B) shows it: each step or node is a box with
rounded corners, its title in bold, its details below; a node labeled by
its actor or kind carries that label in a pill on its top edge
("1 · You", "2 · Claude", "5 · Kept" — « 1 · Vous », « 2 · Claude »,
« 5 · Conservé »); a diagram whose nodes have a reading order numbers
them, in their pills or, where the pills do not, with round badges; and
a diagram with an entry point marks it with a "Start here" pill
(« Commencez ici »); file
names are set in monospace, without parentheses. Coral marks what you
do, blue what Claude does, a dashed grey outline what is kept, and a
plain grey outline the rest; each node keeps the meaning its color has
today. In the light theme the panel is pale, with
a coral rule along the left third of its top edge, and the boxes are
white; in the dark theme the panel is the training's screen — a teal
gradient with the same coral rule — and titles are white. A diagram
MUST write no color of its own: no `style` attribute and no `fill` or
`stroke` other than `none`; each part carries a class of the diagram
vocabulary — `st` with one kind among `you`, `claude`, `kept` and
`neutral`, then `box`, `pill`, `pill-text`, `title`, `sub`, `file`,
`num`, `num-text`, `arrow`, `arrowhead`, `ring`, `note` and `mono` — which the
books' theme, the home pages and the offline manual's stylesheet all
color, and every text of a diagram takes a color from them.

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
  on — each pill's text on its pill, each badge's digit on its badge,
  and the text drawn on the panel against every color of the panel's
  gradient — and every line color 3:1 against the page background
- **AND** a pair below its threshold fails naming the theme and the two
  colors

#### Scenario: The offline manual draws the diagrams in both themes

- **WHEN** the user runs `compagnon docs --write manual.html`
- **THEN** `manual.html` holds the workflow diagram's `<svg role="img"`
  inline, unescaped
- **AND** its styles define the diagram colors for the light scheme and
  for `prefers-color-scheme: dark`

#### Scenario: Every diagram is drawn in the training's style

- **GIVEN** every chapter of both editions and both home pages
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** no diagram holds a `style` attribute, nor a `fill` or a
  `stroke` other than `none`
- **AND** each holds at least one pill, every class it uses belongs
  to the diagram vocabulary, and no `file` text holds a parenthesis
- **AND** the books' theme, both home pages and the offline manual's
  stylesheet each style every class of the vocabulary, in the light and
  in the dark theme, through the `--dg-*` tokens only

#### Scenario: A diagram drawing its own colors is caught

- **GIVEN** a chapter whose diagram holds `style="fill:var(--dg-box)"`,
  one whose diagram uses the class `badge`, one whose diagram holds no
  pill, one whose `file` text reads `(proposal.md)`, and one holding a
  `<text>` with no class
- **WHEN** the check runs on them
- **THEN** the first fails saying the diagram writes its own color
- **AND** the second fails naming the class `badge`, the third saying
  it has no pill, the fourth saying it puts a file name in parentheses,
  and the fifth saying it draws an unstyled text

### Requirement: The documentation's look follows the Mairistem design system

The books' theme (`docs/theme/mairistem.css`, `mairistem.js`), the offline
manual's stylesheet (`crates/compagnon-cli/assets/docs.css`) and the home
pages (`docs/site/index.html`, `docs/site/fr.html`) SHALL follow the
Mairistem design system as the approved mockup shows it: the four brand
colors (coral, deep blue, green, yellow) with black, white and the
system's greys; no blur, and no gradient but the dark diagram panel,
which is the training videos' screen; IBM Plex Sans as the only text
font, a monospace font only for code. Each tunnel chapter of the books
SHALL show, above its title, an eyebrow naming its place — "Step <n> of
5 · <step>" (« Étape <n> sur 5 · <étape> ») — and a five-segment progress
bar; its "Next step" section SHALL be drawn as a dark card; its "Under the
hood" blocks as accordions marked + and −; its example block as a capture
of a Claude Code session in a white frame with a 1 px border. The home
pages SHALL open with the design system's header and product hero, and
show the five steps as cards with a colored top rule.

#### Scenario: The styles hold no gradient, blur or other font

- **GIVEN** `mairistem.css`, `docs.css` and both home pages
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** none holds `gradient(`, `blur(` or `backdrop-filter`, except
  a `gradient(` as the value of `--dg-panel`, the diagram panel's
  background, in a dark theme
- **AND** every `font-family` names IBM Plex Sans, a monospace font, or
  inherits

#### Scenario: A gradient is caught

- **GIVEN** a stylesheet whose hero uses `linear-gradient(…)`
- **WHEN** the check runs on it
- **THEN** it fails naming the file and the gradient

#### Scenario: A gradient outside the dark diagram panel is caught

- **GIVEN** a stylesheet whose light theme sets `--dg-panel` to
  `linear-gradient(…)`
- **WHEN** the check runs on it
- **THEN** it fails naming the file and the gradient
