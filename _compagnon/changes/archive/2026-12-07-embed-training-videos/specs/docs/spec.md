## ADDED Requirements

### Requirement: The training page holds the twelve videos in order

Each edition SHALL hold a chapter `training.md`, titled "Video training"
(« La formation en vidéo »), the second chapter of Discover. It opens by
saying, in plain words, what the training is — twelve short chapters, in
French with French subtitles, about 17 minutes in all, each of which can be
watched on its own — then shows the twelve videos of the Compagnon training
in this order, each under a `### ` heading of its own that names it, and
ends, after `compagnon-c11.mp4`, with a link to the one-page cheat sheet
`compagnon-aide-memoire.pdf` on the documentation site:

| Video | Title | Duration |
|---|---|---|
| `compagnon-c0.mp4` | Introduction | 1:04 |
| `compagnon-c1.mp4` | Claude Code in two minutes | 1:20 |
| `compagnon-c2.mp4` | What is Compagnon? | 1:50 |
| `compagnon-c3.mp4` | Installing and preparing the project | 1:27 |
| `compagnon-c4.mp4` | Asking for a plan from Jira | 2:05 |
| `compagnon-c5.mp4` | Reading the plan | 1:54 |
| `compagnon-c6.mp4` | Correcting, then approving | 1:06 |
| `compagnon-c7.mp4` | Building | 1:15 |
| `compagnon-c8.mp4` | Reviewing, testing, filing away | 1:13 |
| `compagnon-c9.mp4` | When it gets stuck | 1:14 |
| `compagnon-c10.mp4` | The other commands | 1:09 |
| `compagnon-c11.mp4` | Pitfalls and cheat sheet | 1:06 |

No other chapter holds a video player. Each video MUST sit in a
`<figure class="video">` holding, in this order: a `<figcaption>` giving
its title and its duration, one sentence saying what the reader gets from
it, a `<video>` element with `controls` and `preload="none"` whose `src`
is the file on the documentation site
(`https://mairistem.github.io/compagnon/videos/`) and whose `poster` is
the video's title card on the same site (`compagnon-c5.jpg` for
`compagnon-c5.mp4`), and a summary of what the video says, in the
edition's language, of at least 40 words, so that a reader who does not
play it gets its content. The figure and the `<video>` element MUST both
be named by the video's title, so that a screen reader tells the videos of
the page apart. The `<video>` element MUST hold a link to the file whose
text names the video, for a browser that cannot play it. In the English
edition, the figcaption MUST say that the video is in French with French
subtitles, and the fallback link carries `hreflang="fr"`; the `<video>`
element carries no `lang`, which would declare its English name and
fallback French. Like a diagram, a video's figure is not counted in a
chapter's word cap, and its French text follows the lexicon of the French
edition.

#### Scenario: The training page holds every video in order

- **GIVEN** both editions of the documentation
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** `training.md` shows the twelve videos in the table's order,
  each under a `### ` heading, and no other chapter holds a `<video`
- **AND** each figure holds a figcaption with its title and duration, a
  `<video controls preload="none">` named by that title whose `src` and
  `poster` are on the documentation site, and a summary of at least 40
  words

#### Scenario: A video missing from one edition is caught

- **GIVEN** an English `training.md` without `compagnon-c6.mp4`
- **WHEN** the check runs on it
- **THEN** it fails naming `compagnon-c6.mp4` and the English edition

#### Scenario: A video without its summary, poster or autoloading is caught

- **GIVEN** a video figure with no summary, another whose `<video>`
  has no `preload="none"`, a third whose `<video>` is not named by its
  title, and a fourth with no `poster`
- **WHEN** the check runs on them
- **THEN** each fails naming its video

#### Scenario: The English edition says the video is in French

- **GIVEN** an English video figure that does not say the video is in
  French
- **WHEN** the check runs on it
- **THEN** it fails naming the video

#### Scenario: The cheat sheet closes the training

- **GIVEN** both editions of `training.md` and `quickstart.md`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** each links `compagnon-aide-memoire.pdf` on the documentation
  site, after `compagnon-c11.mp4` in `training.md`

### Requirement: Each page points to its video where it helps

Each chapter below SHALL hold, in the section the table gives, a video
card: a `<div class="video-card">` block holding one link to the video's
heading on the training page (`training.md#<anchor>`, relative to the
chapter), whose text reads "Video: <title> · <duration>, in French" in
English and « En vidéo : <titre> · <durée> » in French. Each video has
exactly one card per edition.

| Video | Chapter | Section |
|---|---|---|
| `compagnon-c0.mp4` | `introduction.md` | before "Who decides" |
| `compagnon-c1.mp4` | `installation.md` | "Starting from nothing" |
| `compagnon-c2.mp4` | `workflow.md` | before the first `## ` heading |
| `compagnon-c3.mp4` | `installation.md` | "1. Install Compagnon" |
| `compagnon-c4.mp4` | `guides/mcp.md` | after the diagram, before the first `## ` heading |
| `compagnon-c5.mp4` | `guides/review-a-plan.md` | before the first `## ` heading |
| `compagnon-c6.mp4` | `guides/review-a-plan.md` | the section on asking for changes |
| `compagnon-c7.mp4` | `guides/build-and-file.md` | the section on building |
| `compagnon-c8.mp4` | `guides/build-and-file.md` | the section on archiving |
| `compagnon-c9.mp4` | `faq.md` | "When it gets stuck" (« Quand ça coince ») |
| `compagnon-c10.mp4` | `skills.md` | "How to ask" |
| `compagnon-c11.mp4` | `quickstart.md` | before "Next step" |

#### Scenario: Every card leads to its video

- **GIVEN** both editions of the documentation
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** each of the twelve cards appears exactly once per edition, in
  the chapter the table gives, with its title and duration
- **AND** its link opens the heading of its video on the training page

#### Scenario: A card leading to another video is caught

- **GIVEN** a French `guides/review-a-plan.md` whose card « En vidéo :
  Lire le plan » links the heading of « Corriger, puis approuver »
- **WHEN** the check runs on it
- **THEN** it fails naming `compagnon-c5.mp4` and the French edition

### Requirement: The home pages and the READMEs lead to the training

Each home page SHALL link the training page of its edition
(`en/training.html`, `fr/training.html`) from its first section, next to
the link to the documentation, in a link whose text says it is a video
training and gives its total duration; `README.md` and `README.fr.md`
SHALL each link the training page of their edition.

#### Scenario: Every entry point links the training

- **GIVEN** `docs/site/index.html`, `docs/site/fr.html`, `README.md` and
  `README.fr.md`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** each links the training page of its language
- **AND** on each home page the link comes before the first step of the
  tunnel

### Requirement: The offline manual links to the training videos

The HTML manual written by `compagnon docs` SHALL hold no `<video>`
element: each video's figure keeps its title, its sentence, its duration
and its summary, and the `<video>` element is replaced by a link to the
video on the documentation site, whose text says in words that it opens
the video and names its title and duration — and, in English, that it is
in French: "Watch the video: <title> (<duration>, in French)", « Voir la
vidéo : <titre> (<durée>) ». The manual stays self-contained: the link is followed only when
the reader clicks it.

#### Scenario: The manual holds a link instead of each video

- **WHEN** the user runs `compagnon docs --write manual.html`
- **THEN** `manual.html` holds no `<video`
- **AND** it holds a link to each of the twelve videos on the
  documentation site, with its summary

#### Scenario: A video figure without its title or duration is caught before it reaches the manual

- **GIVEN** a chapter whose video figure has no title or no
  `<figcaption>`, from which the manual builds the link's text
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** the documentation check fails naming the video
- **AND** were it rendered all the same, the manual would still replace
  the `<video>` element with a link to its file, named by the file

### Requirement: The documentation site serves the training files

The published documentation site SHALL serve the twelve videos, their
twelve title cards (`compagnon-c0.jpg` to `compagnon-c11.jpg`) and
`compagnon-aide-memoire.pdf` under `videos/`, taken from the files of the
repository's `formation-v1` GitHub release when the site is built; the
files are not committed to the repository. When the release or one of the
files is missing, the site's build MUST fail naming the missing file,
rather than publish pages whose videos do not play.

#### Scenario: The site carries the release's files

- **GIVEN** a `formation-v1` release holding the twelve videos, their
  title cards and the PDF
- **WHEN** the documentation site is built and deployed
- **THEN** `https://mairistem.github.io/compagnon/videos/compagnon-c0.mp4`
  and the eleven other videos, the twelve title cards and the PDF are
  served

#### Scenario: A missing file stops the deployment

- **GIVEN** a `formation-v1` release without `compagnon-c7.mp4`
- **WHEN** the documentation site is built
- **THEN** the build fails naming `compagnon-c7.mp4`
- **AND** the site already published stays as it was

### Requirement: The French edition uses the training's words

The French edition, its home page `docs/site/fr.html` and `README.fr.md`
SHALL name the five steps of the workflow as the training does —
Demander, Planifier, Approuver, Réaliser, Classer — in prose and in
diagrams, and SHALL give the requests to approve a plan and to archive a
change as the training says them: « Le plan est bon, implémente-le. » and
« Le changement est terminé, archive-le. ». They MUST NOT give the earlier
wordings « Le plan me va », « réalise-le », « réalise la modification »
nor « archive-la » as a request to say to Claude.

#### Scenario: The French edition holds the training's requests

- **GIVEN** the French edition, `docs/site/fr.html` and `README.fr.md`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** none holds « Le plan me va », « réalise-le », « réalise la
  modification » or « archive-la »
- **AND** the workflow diagram of `introduction.md` names Approuver and
  Réaliser, not Valider and Construire

#### Scenario: An earlier wording is caught

- **GIVEN** a French chapter saying « La modification est terminée,
  archive-la »
- **WHEN** the check runs on it
- **THEN** it fails naming « archive-la »

## MODIFIED Requirements

### Requirement: `compagnon docs --print` prints the markdown source to stdout

`compagnon docs --print` MUST print the **markdown source** of the
documentation to stdout, without conversion, except for diagrams and
videos: each `<svg>…</svg>` element is left out, and the `<figcaption>`
that follows it stays, so that a terminal reader sees the caption instead
of drawing instructions; each `<video>…</video>` element is replaced by a
link to the video, as in the HTML manual. The output is useful
for piping into `less`, `bat`, or a tool that consumes markdown
(an LLM, for example).

This form MUST NOT open a browser, MUST NOT write any file, and
MUST return exit code 0.

#### Scenario: `--print` outputs non-empty markdown

- **GIVEN** the current binary
- **WHEN** the user runs `compagnon docs --print`
- **THEN** stdout carries non-empty content (> 1000 bytes — the docs
  have several sections)
- **AND** the content starts with a level-1 markdown heading
  (`# compagnon`)
- **AND** no file is written

#### Scenario: `--print` leaves out the drawings and keeps the captions

- **GIVEN** the current binary, whose introduction holds the workflow
  diagram
- **WHEN** the user runs `compagnon docs --print`
- **THEN** stdout holds no `<svg`
- **AND** it holds the diagram's `<figcaption>` text

#### Scenario: `--print` turns each video into a link

- **GIVEN** the current binary, whose training page holds the video
  `compagnon-c0.mp4`
- **WHEN** the user runs `compagnon docs --print`
- **THEN** stdout holds no `<video`
- **AND** it holds a link to `compagnon-c0.mp4` on the documentation site

### Requirement: The documentation reads as one tunnel in five steps

Each language's `SUMMARY.md` SHALL list, in this order, five parts — the
steps of the tunnel — then the appendices and Contributing, with these
chapters in this order:

| Part (EN / FR) | Chapters |
|---|---|
| Discover / Découvrir | `introduction.md`, `training.md` |
| Get started / Démarrer | `installation.md`, `quickstart.md` |
| Every day / Au quotidien | `skills.md`, `guides/mcp.md`, `guides/review-a-plan.md`, `guides/approve-a-plan.md`, `guides/build-and-file.md` |
| Understand / Comprendre | `workflow.md`, `concepts.md`, `guides/decisions.md`, `roles.md`, `guides/review-record.md` |
| For your team / Pour l'équipe | `guides/existing-project.md`, `guides/team-rollout.md`, `guides/inherited-sources.md`, `guides/artifact-language.md`, `guides/release-notes.md`, `guides/custom-schemas.md` |
| Appendices / Annexes | `reference/cli.md`, `reference/configuration.md`, `reference/file-formats.md`, `reference/json-output.md`, `reference/errors.md`, `glossary.md`, `faq.md`, `guides/example-plan.md` |
| Contributing / Contribuer | `origins.md`, `contributing.md`, `architecture.md`, `reliability.md` |

Each chapter's `# ` heading SHALL equal its `SUMMARY.md` entry. The new
chapter `guides/build-and-file.md` is titled "Building and filing away"
(« Réaliser et classer »), `guides/approve-a-plan.md` "Approving a plan
on GitHub" (« Approuver un plan sur GitHub »), and `training.md` "Video
training" (« La formation en vidéo »). No chapter is nested under
another.

#### Scenario: Both editions list the tunnel, then the appendices

- **GIVEN** both editions of `SUMMARY.md`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** each lists exactly the parts and chapters above, in that order
- **AND** each chapter's `# ` heading equals its entry's title

#### Scenario: A chapter out of its step is caught

- **GIVEN** a `SUMMARY.md` listing `glossary.md` under Discover
- **WHEN** the check runs on it
- **THEN** it fails naming `glossary.md`


#### Scenario: The French chapter on building takes the training's word

- **GIVEN** the French `SUMMARY.md` and `guides/build-and-file.md`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** the chapter's entry and its `# ` heading read « Réaliser et
  classer »

#### Scenario: The training follows the introduction

- **GIVEN** both editions of `SUMMARY.md`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** Discover lists `introduction.md`, then `training.md`
- **AND** the introduction's "Next step" opens the training page, whose
  "Next step" opens `installation.md`

### Requirement: The French edition speaks French

Every French chapter listed in `docs/fr/src/SUMMARY.md`, in all its parts,
and `README.fr.md`, SHALL use the French word wherever one exists,
following this lexicon: change → modification, skill → compétence, spec →
spécification, workflow → déroulé, review → relecture, commit →
enregistrement, pull request and merge request → demande de fusion,
design → conception, template → modèle, and, checked by hand because
« issue » is also French, issue → ticket. The English word
MAY appear only between parentheses, placed after its French equivalent so
that a reader can match the screen ("une compétence (skill)"), and stays
untouched in inline code, fenced code, "Under the hood" blocks, command
names, flags, configuration keys, JSON fields, error codes and paths
(`/compagnon-apply`, `_compagnon/changes/`), and in headings that name an
identifier — a file name, a configuration key, a `compagnon` command.
« artefact » and « delta », defined in the French glossary, are French
terms of the edition; Compagnon's review is « relecture », not « revue ». The
example requests the French edition gives to say to Claude follow the same
lexicon (« Le plan est bon, implémente-le. », not « applique le change »);
« changement », a French word, MAY name a change in those requests, as the
training says « Le changement est terminé, archive-le. ».

#### Scenario: The French book holds no anglicism of the lexicon

- **GIVEN** every French chapter listed in `docs/fr/src/SUMMARY.md` and
  `README.fr.md`
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** none holds, in prose or headings and outside parentheses, the words
  change, changes, skill, skills, spec, specs, workflow, workflows, review,
  reviews, commit, commits, pull request, merge request, design, template
  or templates

#### Scenario: A merge request in prose is caught

- **GIVEN** a French chapter saying « Ouvrez une merge request. »
- **WHEN** the check runs on it
- **THEN** it fails naming « merge request »

#### Scenario: An anglicism in prose is caught

- **GIVEN** a French chapter saying « Relisez le change avant de
  l'archiver »
- **WHEN** the check runs on it
- **THEN** it fails naming « change »

#### Scenario: A change counted after a quantifier or in a heading is caught

- **GIVEN** a French chapter saying « aucun change n'est actif » and
  holding the heading `## Changes`
- **WHEN** the check runs on it
- **THEN** it fails naming « change » and « changes »

#### Scenario: A heading naming an identifier is not prose

- **GIVEN** a French chapter with the headings `## review`, `## design.md`
  and `### compagnon review`
- **WHEN** the check runs on it
- **THEN** it passes

#### Scenario: An anglicism of a technical page is caught

- **GIVEN** a French chapter saying « le design et le template du schéma »
- **WHEN** the check runs on it
- **THEN** it fails naming « design » and « template »

#### Scenario: The French verb « changer » is not an anglicism

- **GIVEN** a French chapter saying « voici ce qui change »
- **WHEN** the check runs on it
- **THEN** it passes

#### Scenario: The English word between parentheses, in code or in a path is allowed

- **GIVEN** a French chapter saying « une compétence (skill) », and
  naming `/compagnon-apply` and `_compagnon/changes/`
- **WHEN** the check runs on it
- **THEN** it passes

#### Scenario: A renamed heading keeps its links

- **GIVEN** a French heading renamed from « Écrire un template » to
  « Écrire un modèle », and a chapter linking to its old anchor
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** the check that every link of the offline manual lands on a
  heading fails until the link names the new anchor

#### Scenario: The training's requests are French

- **GIVEN** a French chapter saying « Le changement est terminé,
  archive-le. »
- **WHEN** the check runs on it
- **THEN** it passes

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
