## MODIFIED Requirements

### Requirement: Under the hood blocks fold away in every rendering

A collapsible "Under the hood" block SHALL be an HTML `<details>` element,
other than a video card (`<details class="video-card">`, which the video
cards' requirement describes),
closed by default (no `open` attribute), whose `<summary>` starts with
"Under the hood" ("Sous le capot" in French) and then names what it
explains, so that two blocks never share a name in a chapter. Its content
is Markdown, separated from `<summary>` by a blank line, and MUST be
rendered both on the website and in the offline manual written by
`compagnon docs`. The block is the native disclosure element: no script,
and the browser makes it operable with the keyboard.

#### Scenario: The offline manual renders a folded block

- **GIVEN** a chapter holding a `<details>` block whose content has a
  fenced code block
- **WHEN** the manual is rendered
- **THEN** it holds the `<details>` element, without an `open` attribute,
  with its `<summary>` and the code block rendered as HTML

#### Scenario: A malformed block is caught

- **GIVEN** a French chapter with a `<details open>` block, and one whose
  summary reads "Details"
- **WHEN** the check runs on it
- **THEN** it fails naming both blocks

#### Scenario: Two blocks with the same name are caught

- **GIVEN** a chapter with two blocks whose summary reads "Under the hood"
- **WHEN** the check runs on it
- **THEN** it fails naming the repeated summary

#### Scenario: A video card is not taken for an Under the hood block

- **GIVEN** a chapter holding a video card, whose summary reads « En
  vidéo : Lire le plan · 1 min 54 »
- **WHEN** the check runs on it
- **THEN** it reports nothing about that block
- **AND** the card's words are not counted in the chapter's word cap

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

No other chapter holds a video player outside the video cards the next
requirement describes. Each video of the training page MUST sit in a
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
  outside a video card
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
card that plays the video in place, so that the reader watches it without
leaving the page. A card is a `<details class="video-card">` element,
closed by default, whose `<summary>` reads "Video: <title> · <duration>, in
French" in English and « En vidéo : <titre> · <durée> » in French, and
which holds, in this order:

- a sentence that places the video in the training, so that a reader who
  plays it is not surprised by how it ends: "Chapter <n> of 11 of the
  Compagnon training. Like each chapter, it ends with an exercise to do
  yourself and what to remember." (« Chapitre <n> sur 11 de la formation
  Compagnon. Comme chaque chapitre, il se termine par un exercice à faire
  vous-même et par ce qu'il faut retenir. »), `<n>` being the number of
  `compagnon-c<n>.mp4`; for `compagnon-c0.mp4`, which has no exercise,
  "The introduction of the Compagnon training: it presents its eleven
  chapters." (« L'introduction de la formation Compagnon : elle présente
  ses onze chapitres. »);
- the video's player, as on the training page: a `<video>` element with
  `controls` and `preload="none"`, whose `src` and `poster` are the video's
  file and title card on the documentation site, named by the video's
  title on the card's own page (`aria-label`), holding a link to the file whose text names the video — in the
  English edition with `hreflang="fr"`, and no `lang` on the `<video>`;
- one link to the video's heading on the training page
  (`training.md#<anchor>`, relative to the chapter), whose text names the
  video and says it leads to its summary and to the whole training, so
  that two cards of one page have two different links: "<title>: summary
  and the whole training" in English, « <titre> : le résumé et toute la
  formation » in French.

Each video has exactly one card per edition. The card is the browser's
native disclosure element, so the keyboard opens and closes it. Closing a
card SHALL pause its video, so that a closed card never keeps playing. A
card loads no video data until the reader plays it; its title card is the
only file it may add to the page's load. Like a figure, a card is not
counted in a chapter's word cap.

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
  the chapter the table gives, closed, its summary giving its title and
  duration
- **AND** before its player, it holds the sentence that places its video
  in the training
- **AND** it holds the `<video controls preload="none">` of its own video,
  named by its title, with its poster and fallback link
- **AND** its link opens the heading of its video on the training page

#### Scenario: A card leading to another video is caught

- **GIVEN** a French `guides/review-a-plan.md` whose card « En vidéo :
  Lire le plan » links the heading of « Corriger, puis approuver »
- **WHEN** the check runs on it
- **THEN** it fails naming `compagnon-c5.mp4` and the French edition

#### Scenario: A card playing another video, or loading it early, is caught

- **GIVEN** an English `guides/build-and-file.md` whose card "Video:
  Building" plays `compagnon-c8.mp4`, and a French `faq.md` whose card
  player has no `preload="none"`, and a French `faq.md` whose card does
  not say that its video is chapter 9 of the training
- **WHEN** the check runs on them
- **THEN** each fails naming its video and its edition

#### Scenario: Closing a card pauses its video

- **GIVEN** the published page `guides/review-a-plan.html`, its card « En
  vidéo : Lire le plan » opened and its video playing
- **WHEN** the reader closes the card, with the mouse or the keyboard
- **THEN** the video is paused
- **AND** before the reader pressed play, the page requested no
  `compagnon-c5.mp4` data

### Requirement: The offline manual links to the training videos

The HTML manual written by `compagnon docs` SHALL hold no `<video>`
element: each video's figure keeps its title, its sentence, its duration
and its summary, each video card keeps its summary line and its link to
the training, and the `<video>` element is replaced by a link to the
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
- **AND** each video card holds a link to its video named by the video's
  title and duration, not by a figure that comes before the card
- **AND** each video card keeps its summary line, and its link to the
  training opens the video's section within the manual

#### Scenario: A video figure without its title or duration is caught before it reaches the manual

- **GIVEN** a chapter whose video figure has no title or no
  `<figcaption>`, from which the manual builds the link's text
- **WHEN** the test suite of `compagnon-cli` runs
- **THEN** the documentation check fails naming the video
- **AND** were it rendered all the same, the manual would still replace
  the `<video>` element with a link to its file, named by the file
