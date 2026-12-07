# Design: Play each video in place, from its card

## Context

Today a video card is a `<div class="video-card">` around one Markdown link
to the video's heading on `training.md`. The training page holds the only
players: a `<figure class="video">` per video, with a `<video controls
preload="none">` named by its title (`aria-label`), a `poster`, and a
fallback link. `docs_checks.rs` checks both: `video_problems` checks a
figure and its player, `video_placement_problems` refuses a `<video` outside
`training.md`, `video_card_problems` checks each card's place, text and
target. `docs.rs::without_videos` replaces every `<video>…</video>` with a
link, naming it from the `<figcaption>` of the closest `<figure>` before it.
The chapters' prose walker already leaves `<details>` blocks out of word
counts, and the "Under the hood" check (`details_problems`) requires every
`<details>` summary to start with "Under the hood" / « Sous le capot ».

The decisions in `_compagnon/decisions/` concern the CLI's architecture and
the workflow; none constrains the documentation's markup. The checks stay in
`compagnon-cli` with the other documentation checks, as decision 0002's crate
graph places them.

## Goals / Non-Goals

Goals: a card plays its video in the page, keyboard-operable, loading no
video data before play, and the checks guard it as they guard the training
page's players.

Non-goals: changing the training page, the published files or the
deployment; pausing one video when another starts; transcripts.

## Decisions

### Decision: The card is a native `<details>`, holding the same player as the training page

```html
<details class="video-card">
<summary>En vidéo : Lire le plan · 1 min 54</summary>

Chapitre 5 sur 11 de la formation Compagnon. Comme chaque chapitre, il se termine par un exercice à faire vous-même et par ce qu'il faut retenir.

<video controls preload="none" src="https://mairistem.github.io/compagnon/videos/compagnon-c5.mp4" poster="https://mairistem.github.io/compagnon/videos/compagnon-c5.jpg" aria-label="Lire le plan"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c5.mp4">Lire le plan (vidéo)</a></video>

[Lire le plan : le résumé et toute la formation](../training.md#5-lire-le-plan)

</details>
```

The sentence above the player says which chapter of the training the
video is, because each of chapters 1 to 11 ends on an exercise addressed
to a trainee ("À vous") and a recap: a reader who came for one answer is
told so before pressing play. The introduction, chapter 0, has no exercise
and says so differently.

The player takes the `src`, `poster`, `controls`, `preload="none"` and
fallback link of the video's player on `training.md` (in English, the
fallback link keeps `hreflang="fr"`), but not its name: on the training
page the player is named by `aria-labelledby` pointing at the title in its
figure's caption, an id that does not exist on the card's page. The card's
player is named by `aria-label="<title>"` instead, so that two cards of one
page (c5 and c6, c7 and c8) are told apart. The browser gives `<details>` its keyboard behavior and
its open/closed state to screen readers, with no script; the blank lines
let mdBook render the training link as Markdown.

**Alternatives considered**: a link that opens the player in a dialog over
the page needs a script for the focus trap, the Escape key and the return of
focus, and does nothing without it; a player always shown in the page puts
the poster and the controls in the middle of the reading for readers who do
not want the video; an `<iframe>` of the training page loads a whole page per
card.

### Decision: A small script pauses the video when its card closes

`docs/theme/mairistem.js` listens to the `toggle` event of every
`details.video-card` and, when the card is closed, pauses each `<video>` it
holds. A closed `<details>` hides its content but does not stop a playing
video, whose sound would carry on.

**Alternatives considered**: no script, at the cost of a video that keeps
playing out of sight; pausing on scroll out of view, which would stop a
video the reader is listening to while reading on.

### Decision: The checks check a card's player with the training page's rules

`video_card_problems` reads each `<details class="video-card">` block: its
`<summary>` text (title and duration, as the card's link text is checked
today), its single `<video>` (with the checks `video_problems` applies to a
training player: `controls`, `preload="none"`, `src` and `poster` on the
site, the `aria-label`, the fallback link, `hreflang="fr"` and no `lang` in
English), and its link to `training.md#<slug>` with the expected text. The
player's checks are extracted from `video_problems` into a function both
call, given the name the player must carry: `aria-labelledby` equal to the
figure's title id on the training page, `aria-label` equal to the video's
title in a card. `video_placement_problems` accepts a `<video` outside `training.md`
only inside a video card. `details_problems` skips the blocks whose class
is `video-card`.

**Alternatives considered**: a second, separate set of player checks for
the cards, which would drift from the training page's.

### Decision: The manual names a card's video link from the card

`without_videos` names the link from the closest container before the
`<video>`: when a `<details class="video-card">` opens after the last
`<figure`, it takes the title and duration from the card's summary (the
text after "Video: " or « En vidéo : », split at " · ", without ", in
French"), else from the figure's caption as today. The link's text stays
"Watch the video: <title> (<duration>, in French)" / « Voir la vidéo :
<titre> (<durée>) ». The card and its training link stay in the manual,
where the training link already becomes an in-page anchor.

**Alternatives considered**: taking the name from the `aria-label` alone,
which has no duration; leaving the card's player out of the manual, which
would leave a card with nothing to open.

## Risks / Trade-offs

- [A page loads the title card of each card it holds, about 30 KB each, at
  most two per page] → The spec allows the title card and nothing else; the
  videos stay `preload="none"`. Setting the poster from a script on opening
  was rejected: without the script, the player would have no image.
- [Without the script, a closed card keeps playing] → The video still has
  its own controls, and the script is part of every page of the site.
- [A card in the middle of a page opens to a tall player] → The theme caps
  the player's width to the text column and keeps its aspect ratio, so the
  page grows by the height of a 16:9 video and no more.

## Migration Plan

Nothing to migrate: the cards keep their place, their text and their link's
target. Rollback is a revert of the change.
