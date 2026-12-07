# Proposal: Embed the Compagnon training videos in the documentation

## Why

The twelve videos of the Compagnon training (`compagnon-c0.mp4` to
`compagnon-c11.mp4`, about 16 min 40 in all, in French with burned-in
subtitles) show each step of the workflow on real screens. Today a reader
only gets text and diagrams, and nothing on the site points to them. The
French edition also says the steps and the four requests differently from
the videos ("Valider", "Construire", "Le plan me va, réalise la
modification", "archive-la"), so a reader who watches a video and then reads
the page beside it finds two vocabularies.

## What Changes

- A new chapter, "Video training" (« La formation en vidéo »), follows the
  introduction in Discover: the twelve videos in order, each with its
  title card as a still image before it plays, its title, one sentence of
  context, its duration and a text summary of what it says, then the
  one-page cheat sheet `compagnon-aide-memoire.pdf`. It is the one address
  to give someone who wants to learn Compagnon, and the training can be
  followed from start to end. The English edition shows the same videos and
  says they are in French, with French subtitles; its summaries are in
  English.
- In the pages, a small "Video" card (« En vidéo ») sits where each video
  helps most and opens it on the training page: c0 in the introduction, c1
  and c3 in the installation chapter, c2 in "How it works", c4 in the Jira
  guide, c5 and c6 in "Reviewing a plan", c7 and c8 in "Building and filing
  away", c9 in a new FAQ section "When it gets stuck", c10 in "Talking to
  Claude", c11 in the quickstart beside the cheat sheet. The reader finds
  the video at the moment they need it, without a player in every page.
- Both home pages link the training from their first section, with its
  total duration, and both READMEs link it.
- The videos, their title cards and the cheat sheet are published as files of a dedicated
  GitHub release (`formation-v1`), outside the repository's history, and the
  documentation site serves them from its own address. A video loads only
  when the reader plays it.
- `compagnon docs` keeps writing a self-contained manual: each video becomes a
  link to it on the site, with its title and duration. `compagnon docs --print`
  does the same.
- The French edition takes the videos' words: the five steps are Demander ·
  Planifier · Approuver · Réaliser · Classer; the requests are "Le plan est
  bon, implémente-le." and "Le changement est terminé, archive-le."; the
  chapter "Réaliser et ranger" becomes « Réaliser et classer ». The English
  edition already uses the same words and does not change.
- The tests check that the training page holds every video in order, that
  every card is where this change puts it and opens its video, that the
  entry points link the training, and that the manual written by
  `compagnon docs` holds no video.

Not in this change: redrawing the diagrams in the style of the videos (it
needs a mockup approved first, as the documentation's existing rule
requires: a follow-up change), WebVTT subtitle files, and the video content
itself.

## Capabilities

### New Capabilities

### Modified Capabilities

- docs

### Removed Capabilities

## Impact

- Documentation: a new chapter `training.md` and its entry in `SUMMARY.md`,
  and ten chapters in each edition (`introduction.md`,
  `reference/cli.md`,
  `installation.md`, `quickstart.md`, `skills.md`, `workflow.md`, `faq.md`,
  `guides/mcp.md`, `guides/review-a-plan.md`, `guides/build-and-file.md`)
  plus the French title change in `SUMMARY.md` and in every link to that
  chapter, both home pages, `README.md` and `README.fr.md`.
- The documentation theme (`docs/theme/mairistem.css`) styles the video
  figure and the video card in the light and dark themes.
- `compagnon-cli`: the manual renderer (`docs.rs`) replaces videos with links,
  and the help of `compagnon docs --print` (`main.rs`) says so;
  the documentation checks (`docs_checks.rs`) gain the video checks and accept
  « archive-le » as the French archiving request.
- The docs deployment (`.github/workflows/docs.yml`) copies the release's
  files into the published site.
- A maintainer publishes the `formation-v1` release with the twelve videos,
  their twelve title cards and the PDF before the pages go live.

## Domains

- [ ] security — the deployment reads a release of the same repository with its default read token; nothing new is trusted
- [ ] personal-data — the videos use an anonymized project; the site embeds no third-party player and sets no cookie
- [x] user-interface
- [ ] performance — the videos load only when played (`preload="none"`), so pages weigh what they weigh today
- [x] operations
- [ ] migration

## Release note

- Added: A "Video training" page shows the twelve videos of the Compagnon training (in French, with subtitles) in order, each with a text summary, and every page links the video that illustrates it; the offline manual links to them.
- Changed: The French documentation uses the words of the training: "Approuver", "Réaliser", "Le plan est bon, implémente-le", "Le changement est terminé, archive-le", and the chapter "Réaliser et classer".
