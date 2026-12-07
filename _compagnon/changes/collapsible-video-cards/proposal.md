# Proposal: Play each video in place, from its card

## Why

A "Video" card (« En vidéo ») in a page opens the training page: the reader
leaves the chapter they were reading, watches the video, then has to come back
and find where they were. Playing the video where the card sits keeps them in
their reading.

## What Changes

- Each video card unfolds in place. Closed, it shows the same line as today,
  "Video: <title> · <duration>, in French" (« En vidéo : <titre> ·
  <durée> »), drawn as a button; opened, it says which chapter of the
  training the video is and that, like each chapter, it ends with an
  exercise to do yourself, then shows the video's player, with
  its title card, and a link to the video's section on the training page,
  where its summary and the rest of the training are. Closing the card
  pauses the video.
- A card loads no video data until the reader presses play, as on the
  training page; its title card, a small image, is the only file it adds to
  the page.
- The training page does not change: it stays the whole course, the twelve
  videos in order with their summaries, and the address to give someone who
  wants to learn Compagnon.
- The offline manual written by `compagnon docs`, and `compagnon docs --print`,
  replace a card's player with a link to the video, as they do on the training
  page, and keep its link to the training.
- The tests check that each card holds the player of its own video, named by
  its title, and still leads to its section of the training page.

Not in this change: transcripts of the videos, and the content of the
videos.

## Capabilities

### New Capabilities

### Modified Capabilities

- docs

### Removed Capabilities

## Impact

- Documentation: the twelve cards of each edition, in `introduction.md`,
  `installation.md`, `workflow.md`, `guides/mcp.md`,
  `guides/review-a-plan.md`, `guides/build-and-file.md`, `faq.md`,
  `skills.md` and `quickstart.md`.
- The documentation theme: `docs/theme/mairistem.css` draws the closed and
  open card in the light and dark themes, and `docs/theme/mairistem.js`
  pauses a video when its card closes.
- `compagnon-cli`: the documentation checks (`docs_checks.rs`) check the new
  card; the manual renderer (`docs.rs`) names a card's video link from the
  card; the manual's stylesheet (`assets/docs.css`) draws the card.
- No change to the deployment (`.github/workflows/docs.yml`) nor to the files of the `formation-v1` release.

## Domains

- [ ] security — no new input, dependency or secret: the cards play files the site already serves
- [ ] personal-data — the site embeds no third-party player and sets no cookie, as before
- [x] user-interface
- [x] performance
- [ ] operations — `.github/workflows/docs.yml` and the release's videos, title cards and cheat sheet do not change; only the pages and the theme the workflow already publishes do
- [ ] migration — the cards' links keep their targets; no consumer reads the card's markup

## Release note

- Changed: A "Video" card in a page of the documentation now plays its video in place, without leaving the page, and still links to the video's section of the training.
