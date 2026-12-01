# Prompts for the style tests

Two scenes to test the style: the journey of a change, and from a Jira ticket
to a plan. Each prompt is the style bible, then the characters, then the scene.
Each scene comes in two versions: daytime (light theme) and evening (dark
theme).

The scenes are told in panels, one image per panel. Claude is a small white
robot with terracotta ear-cups (chosen by the owner after the first test).

The images must hold **no text at all**: the labels (steps, speech, file
names) are added in the page, in French and in English, so that they stay
readable, translatable and accessible.

---

## 1. Style bible (put it at the start of every prompt)

```text
Flat, hand-crafted cartoon illustration for software documentation, in the spirit of warm hand-painted Japanese animation backgrounds, but simplified: soft flat colour shapes, no gradients, no glow, no blur, no photorealism, no 3D render. Clean, slightly rounded dark-navy outlines (#00263a) of even thickness on characters and objects; the background (walls, sky, distant elements) has no outlines. Gentle, friendly, calm mood. Front view of the room, like a stage set, everything readable at small size; generous empty space; no clutter.

Palette (use only these, plus white): wall cream #f4efe4, wooden floor #e2d2b6, desk wood #e9c9a3, navy #004c66, deep ink #00263a, terracotta #d97757, light terracotta #eaa486, sunny yellow #ffc94d, mint green #3fd9b6, leaf green #4fa77f, sky blue #cfeaf5, light grey #c9d6db, coral #ff8a70 (only small accents).

Absolutely no text, letters, numbers, logos, signatures or watermarks anywhere in the image: screens show abstract coloured lines, papers show grey lines, sticky notes are blank.

Format: each panel is a separate image, 4:3 landscape (1600 × 1200 px), PNG, no frame around the panel, no arrows between panels (the page places the panels side by side on a computer and stacks them on a phone, with the text in HTML below each one). Keep the background simple: one plant, one clock, one window.
```

## 2. Characters (always the same, in every image)

```text
Two recurring characters, always drawn the same way:

1. "You", the human user: a young adult office worker of neutral appearance, round head with small dot eyes, rosy cheeks, short dark-brown hair, simple navy-blue (#004c66) sweater, dark trousers. Friendly, simple, about 1/4 of the image height when standing.

2. "Claude", the AI colleague: a small friendly round white robot with a dark visor face showing two happy curved eyes, terracotta (#d97757) ear-cups on each side of its head, and a small plain terracotta circle on its chest (no star, no asterisk, no logo). It sits in an office chair at its own desk like a colleague, same size as the human when seated. Keep it identical in every image. It must be clearly original: not a known mascot or character.

Colour meaning, never broken: navy is always the user, terracotta is always Claude. Every arrow that shows an action by Claude is terracotta (#d97757); every arrow that shows an action by the user is navy (#004c66). Other people, if any, wear light grey.
```

## 3. Scene A — The journey of a change, three panels (daytime)

The same office in the three panels: the user and Claude share a long wooden
desk, side by side; a whiteboard on an easel and a grey filing cabinet stand
behind them.

### Panel A1 — You ask, Claude plans

```text
[Style bible] [Characters]

Panel 1 of 3. The user sits at the desk with a white mug and a closed laptop, turned towards Claude, one open hand held out as if asking a colleague a favour; an empty white speech bubble above the user (no text inside). Claude sits next to the user, writing on a sheet with a pen, a neat stack of white sheets with grey lines beside it: it is writing a plan. Behind: the whiteboard (empty), the filing cabinet, a window with blue sky and the sun, a wall clock.
```

### Panel A2 — You approve, or send it back

```text
[Style bible] [Characters]

Panel 2 of 3. The user stands at the whiteboard, pointing at two sheets pinned on it, with an empty navy rectangular stamp frame across them (no letters) and a green round check mark. A dashed navy curved arrow goes from the whiteboard back down to Claude's desk (the user sends corrections). Claude sits at the desk, watching the user. Same office, same window, same clock.
```

### Panel A3 — Claude builds, then files the plan

```text
[Style bible] [Characters]

Panel 3 of 3. Claude sits at the desk typing on an open dark laptop showing short mint-green lines of code, with a green round check mark floating near the screen: it is building and testing. The user sits next to Claude, relaxed, watching. On the right, an open drawer of the grey filing cabinet with a white sheet going into it, and a terracotta (#d97757) curved arrow from Claude's laptop to the drawer: Claude files the plan away. Same office, same window, same clock.
```

### Scene A — evening version (add to each panel)

```text
Same panel, same composition and characters, in the evening: wall deep blue-teal #1c4a5c, floor slate #3b4f55, desk darker wood #b89a78, the window shows a night sky #00263a with a pale crescent moon and a few stars. Characters and objects keep their colours. The user's sweater is light blue #7cc8e2 instead of navy so it stays visible, and navy arrows become light blue #7cc8e2. Flat colours only, no lamp glow.
```

## 4. Scene B — From a Jira ticket to a plan, three panels (daytime)

Same office, same characters, same desk.

### Panel B1 — You ask for a plan for a ticket

```text
[Style bible] [Characters]

Panel 1 of 3. The user sits at the desk, turned towards Claude, one open hand held out, asking for something; an empty white speech bubble above the user (no text inside). A small blank yellow ticket card lies on the desk between them (no text). Claude listens, attentive. Behind: a large window with blue sky.
```

### Panel B2 — Claude reads the ticket in Jira, once

```text
[Style bible] [Characters]

Panel 2 of 3. Through the large window, in the sky, a cloud drawn with a dashed navy outline and no fill: an external service, outside the office. A small blank yellow ticket card comes out of that cloud, and a dotted terracotta (#d97757) arrow goes from the cloud, through the window, to Claude's open laptop. Claude reads the screen attentively; a small plain padlock icon floats near the arrow (Claude reads, never writes). The user waits at the desk.
```

### Panel B3 — Claude hands back the plan

```text
[Style bible] [Characters]

Panel 3 of 3. Claude hands the user one large white sheet of paper; its first line is a thick terracotta line, the other lines grey. A short terracotta curved arrow goes from Claude to the sheet. The user takes it, smiling. Same office, same window.
```

### Scene B — evening version (add to each panel)

```text
Same panel, same composition and characters, in the evening: wall deep blue-teal #1c4a5c, floor slate #3b4f55, desk darker wood #b89a78, the window shows a night sky #00263a with a pale crescent moon and a few stars; the dashed cloud keeps its dashed outline, now light #f2f7f8. The user's sweater is light blue #7cc8e2. Flat colours only, no glow.
```

## 5. Negative prompt (if the tool accepts one)

```text
text, letters, words, numbers, captions, logo, watermark, signature, gradient, glow, blur, bokeh, photorealistic, 3D render, isometric, anime character from an existing film, known mascot, clutter, dark shadows, extra limbs, distorted faces
```

## 6. What to send back

- For each panel: the daytime image and the evening image, as PNG, 1600 × 1200 px
  (or SVG if the tool can produce clean vector files: lighter, sharper, and the
  colours can follow the theme).
- The tool and model used, and the exact prompt, so that the 16 diagrams can
  be produced the same way.
