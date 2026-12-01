# Prompts for the style tests

Two scenes to test the style: the journey of a change, and from a Jira ticket
to a plan. Each prompt is the style bible, then the characters, then the scene.
Each scene comes in two versions: daytime (light theme) and evening (dark
theme).

The images must hold **no text at all**: the labels (steps, speech, file
names) are added in the page, in French and in English, so that they stay
readable, translatable and accessible.

---

## 1. Style bible (put it at the start of every prompt)

```text
Flat, hand-crafted cartoon illustration for software documentation, in the spirit of warm hand-painted Japanese animation backgrounds, but simplified: soft flat colour shapes, no gradients, no glow, no blur, no photorealism, no 3D render. Clean, slightly rounded dark-navy outlines (#00263a) of even thickness on characters and objects; the background (walls, sky, distant elements) has no outlines. Gentle, friendly, calm mood. Front view of the room, like a stage set, everything readable at small size; generous empty space; no clutter.

Palette (use only these, plus white): wall cream #f4efe4, wooden floor #e2d2b6, desk wood #e9c9a3, navy #004c66, deep ink #00263a, terracotta #d97757, light terracotta #eaa486, sunny yellow #ffc94d, mint green #3fd9b6, leaf green #4fa77f, sky blue #cfeaf5, light grey #c9d6db, coral #ff8a70 (only small accents).

Absolutely no text, letters, numbers, logos, signatures or watermarks anywhere in the image: screens show abstract coloured lines, papers show grey lines, sticky notes are blank.

Format: wide landscape, 5:3 aspect ratio (1600 × 960 px), PNG with a plain background colour (no transparency).
```

## 2. Characters (always the same, in every image)

```text
Two recurring characters, always drawn the same way:

1. "You", the human user: a young adult office worker of neutral appearance, round head with small dot eyes, rosy cheeks, short dark-brown hair, simple navy-blue (#004c66) sweater, dark trousers. Friendly, simple, about 1/4 of the image height when standing.

2. "Claude", the AI colleague: a small, round, soft terracotta (#d97757) creature shaped like a rounded bean, with a lighter terracotta (#eaa486) belly patch, two big white oval eyes with dark pupils, rosy cheeks, a small smile, no arms or tiny stubby ones. A thin antenna on top ends in a small yellow (#ffc94d) eight-point spark. It wears a white office badge on a navy lanyard. It sits in an office chair at its own desk like a colleague. It must be clearly original: not a known mascot or character.

Colour meaning, never broken: navy is always the user, terracotta is always Claude. Other people, if any, wear light grey.
```

## 3. Scene A — The journey of a change (daytime)

```text
[Style bible] [Characters]

Scene: a cosy open-plan office seen from the front, read from left to right like a comic strip, five stations side by side on one floor line:

1. Left: "You" sitting at a wooden desk with a white mug, turned towards Claude's desk, one hand raised as if asking a colleague a question; an empty white speech bubble above (no text inside).
2. Claude sitting at the next desk, behind a closed grey laptop seen from the side, with a small fanned stack of four white sheets with grey lines next to it: it is writing a plan.
3. Centre: a whiteboard on an easel with two sheets pinned on it and a navy rectangular stamp mark across them (an empty stamp frame, no letters). "You" stands next to it, pointing at the sheets, approving. A dotted navy curved arrow goes from the whiteboard back to Claude's desk (corrections).
4. Claude at a third desk, wearing a small yellow hard hat, in front of a dark screen showing short mint-green lines of code, a mint-green round check mark floating near the screen: it is building and testing.
5. Right: a light-grey metal filing cabinet with three drawers, a white sheet being filed on top: the plan is archived.

Background: a window top right with blue sky and one white cloud and the sun, a round wall clock, a potted plant. Leave a 20 % empty band of floor at the bottom (labels will be added there in the page).
```

### Scene A — evening version

```text
Same image, same composition and characters, in the evening: wall deep blue-teal #1c4a5c, floor slate #3b4f55, desks darker wood #b89a78, the window shows a night sky #00263a with a pale crescent moon and a few stars, a dark blue-teal cloud. Characters and objects keep their colours. "You" wears light blue #7cc8e2 instead of navy so it stays visible. Soft, quiet, no lamp glow (flat colours only).
```

## 4. Scene B — From a Jira ticket to a plan (daytime)

```text
[Style bible] [Characters]

Scene: the same cosy office, seen from the front, read from left to right:

1. Left: "You" sitting at a wooden desk with a white mug, turned towards Claude, one hand raised, asking for something; an empty white speech bubble above (no text).
2. Centre: Claude sitting at the next desk in front of an open dark laptop showing mint-green lines, reading attentively.
3. Behind them, a large window shows the sky; in the sky, a cloud drawn with a dashed navy outline and no fill (it is "outside": an external service). A small yellow ticket card (blank, no text) comes out of that cloud, and a dotted terracotta arrow goes from the cloud, through the window, to Claude's laptop: Claude reads it once.
4. Right: a small side table with one large white sheet of paper standing up, its first line drawn as a thick terracotta line and the other lines grey; a dotted terracotta arrow goes from Claude's laptop to this sheet: Claude hands back the plan.

A potted plant at the far right. Leave a 20 % empty band of floor at the bottom (labels will be added there in the page).
```

### Scene B — evening version

```text
Same image, same composition and characters, in the evening: wall deep blue-teal #1c4a5c, floor slate #3b4f55, desks darker wood #b89a78, the window shows a night sky #00263a with a pale crescent moon and a few stars; the dashed cloud keeps its dashed outline, now light (#f2f7f8). "You" wears light blue #7cc8e2. Flat colours only, no glow.
```

## 5. Negative prompt (if the tool accepts one)

```text
text, letters, words, numbers, captions, logo, watermark, signature, gradient, glow, blur, bokeh, photorealistic, 3D render, isometric, anime character from an existing film, known mascot, clutter, dark shadows, extra limbs, distorted faces
```

## 6. What to send back

- For each scene: the daytime image and the evening image, as PNG, 1600 × 960 px
  (or SVG if the tool can produce clean vector files: lighter, sharper, and the
  colours can follow the theme).
- The tool and model used, and the exact prompt, so that the 16 diagrams can
  be produced the same way.
