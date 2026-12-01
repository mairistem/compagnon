#!/usr/bin/env python3
"""Builds the mockup of the isometric diagrams (index.html, next to this file).

Version 2, after the critique of three experts (information design, brand
illustration, newcomers and accessibility). The rules it follows:

1. Colour names an actor and nothing else: coral is you, navy is Claude.
   Files, crates and tools stay neutral.
2. A dashed outline means one thing: outside the product.
3. Text that carries meaning is upright, at 14 units or more. Slanted capitals
   on the rising face only repeat what an upright text already says.
4. Every link has a direction (an arrow) and a verb.
5. Height means something: a gate, a dependency, a container.
6. A label sits next to its object; no long leader lines.

The diagrams are plain SVG, as the chapters will hold them: each face is a
<rect> in a <g> carrying one of the fixed isometric matrices. This script only
does the arithmetic of the projection once.
"""

from pathlib import Path

C, S = 0.866, 0.5  # cos 30°, sin 30°


def f(x):
    return f"{x:.1f}".rstrip("0").rstrip(".")


def P(X, Y, u, v, z=0):
    """Screen point of (u, v, z) for a volume whose back ground corner is at (X, Y)."""
    return (X + C * (u - v), Y + S * (u + v) - z)


def pts(*ps):
    return " ".join(f"{f(x)},{f(y)}" for x, y in ps)


ON = {"coral": "on-accent", "navy": "on-navy"}


class Fig:
    def __init__(self, name, w, h, family, label):
        self.name, self.w, self.h, self.family, self.aria = name, w, h, family, label
        self.parts = []

    def add(self, s):
        self.parts.append(s)

    def svg(self):
        n = self.name
        defs = (
            f'<defs><pattern id="dg-{n}-grid" width="69.28" height="40" patternUnits="userSpaceOnUse">'
            '<path d="M0,0 L69.28,40 M69.28,0 L0,40" style="stroke:var(--dg-grid)" stroke-width="0.75" fill="none"/></pattern>'
            f'<marker id="dg-{n}-arrow" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">'
            '<path d="M0,0 L10,5 L0,10 z" style="fill:var(--dg-line)"/></marker>'
            f'<marker id="dg-{n}-arrow-you" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5" markerHeight="5" orient="auto-start-reverse">'
            '<path d="M0,0 L10,5 L0,10 z" style="fill:var(--dg-you)"/></marker>'
            f'<marker id="dg-{n}-arrow-claude" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5" markerHeight="5" orient="auto-start-reverse">'
            '<path d="M0,0 L10,5 L0,10 z" style="fill:var(--dg-claude)"/></marker></defs>'
            f'<rect width="{self.w}" height="{self.h}" fill="url(#dg-{n}-grid)"/>'
        )
        return (f'<svg class="iso {self.family}" viewBox="0 0 {self.w} {self.h}" role="img" aria-label="{self.aria}">\n'
                + defs + "\n" + "\n".join(self.parts) + "\n</svg>")

    def box(self, X, Y, w, d, h, right="side", tag=None, top="top", left="front",
            shadow=True, dashed=False, tag_size=15):
        """A volume. Its rising face (along -v, length d) carries the colour and the tag."""
        out = ["<g>"]
        if shadow:
            k = h * 0.6 + 8
            out.append(f'<polygon points="{pts(P(X,Y,k*.2,k), P(X,Y,w+k*.2,k), P(X,Y,w+k*.2,d+k), P(X,Y,k*.2,d+k))}" '
                       'style="fill:var(--dg-shadow)"/>')
        dash = ' stroke-dasharray="6 4"' if dashed else ""
        st = lambda kind: (f'style="fill:var(--dg-{kind});stroke:var(--dg-outline)" stroke-width="1.5" '
                           f'stroke-linejoin="miter"{dash}')
        out.append(f'<g class="face {top}" transform="matrix(0.866 0.5 -0.866 0.5 {f(X)} {f(Y-h)})">'
                   f'<rect width="{f(w)}" height="{f(d)}" {st(top)}/></g>')
        out.append(f'<g class="face {left}" transform="matrix(0.866 0.5 0 1 {f(X-C*d)} {f(Y+S*d-h)})">'
                   f'<rect width="{f(w)}" height="{f(h)}" {st(left)}/></g>')
        g = (f'<g class="face {right}" transform="matrix(0.866 -0.5 0 1 {f(X+C*(w-d))} {f(Y+S*(w+d)-h)})">'
             f'<rect width="{f(d)}" height="{f(h)}" {st(right)}/>')
        if tag:
            fill = ON.get(right, "ink")
            g += (f'<text x="10" y="{f(h/2+tag_size*0.36)}" class="cap" font-size="{tag_size}" '
                  f'style="fill:var(--dg-{fill})">{tag}</text>')
        out.append(g + "</g></g>")
        self.add("".join(out))

    def text(self, x, y, s, size=14, color="muted", weight=None, anchor="start", mono=False, cap=False):
        w = f' font-weight="{weight}"' if weight else ""
        cls = " ".join(c for c, on in (("mono", mono), ("cap", cap)) if on)
        cls = f' class="{cls}"' if cls else ""
        self.add(f'<text x="{f(x)}" y="{f(y)}" text-anchor="{anchor}" font-size="{size}"{w}{cls} '
                 f'style="fill:var(--dg-{color})">{s}</text>')

    def label(self, x, y, who, name, subs, anchor="start", who_color=None):
        """An upright label: the actor in small capitals, the name, then muted lines."""
        dy = 0
        if who:
            self.text(x, y, who, 13, who_color, 700, anchor, cap=True)
            dy = 20
        self.text(x, y + dy, name, 16, "ink", 600, anchor)
        for i, s in enumerate(subs):
            self.text(x, y + dy + 20 + i * 18, s, 14, "muted", None, anchor)

    def rail(self, a, b, color, arrow=True, dashed=False, width=3):
        m = f' marker-end="url(#dg-{self.name}-arrow-{color})"' if arrow else ""
        da = ' stroke-dasharray="7 5"' if dashed else ""
        tok = "you" if color == "you" else "claude"
        self.add(f'<line x1="{f(a[0])}" y1="{f(a[1])}" x2="{f(b[0])}" y2="{f(b[1])}" '
                 f'style="stroke:var(--dg-{tok})" stroke-width="{width}" stroke-linecap="round"{da}{m}/>')

    def dot(self, p, color, full):
        tok = "you" if color == "you" else "claude"
        if full:
            self.add(f'<circle cx="{f(p[0])}" cy="{f(p[1])}" r="5" style="fill:var(--dg-{tok})"/>')
        else:
            self.add(f'<circle cx="{f(p[0])}" cy="{f(p[1])}" r="8" style="fill:var(--dg-bg);stroke:var(--dg-{tok})" stroke-width="3"/>')

    def pill(self, p, s, color, angle=-30, width=None):
        """A tag on a rail, like the ticket numbers of the reference: white, outlined, a dot before the text."""
        tok = "you" if color == "you" else "claude"
        width = width or (len(s) * 8.4 + 40)
        self.add(f'<g transform="translate({f(p[0])} {f(p[1])}) rotate({angle})">'
                 f'<rect x="{f(-width/2)}" y="-15" width="{f(width)}" height="30" rx="15" '
                 f'style="fill:var(--dg-bg);stroke:var(--dg-{tok})" stroke-width="2.5"/>'
                 f'<circle cx="{f(-width/2+16)}" cy="0" r="5" style="fill:var(--dg-{tok})"/>'
                 f'<text x="{f(-width/2+28)}" y="5" font-size="14" font-weight="600" class="mono" '
                 f'style="fill:var(--dg-ink)">{s}</text></g>')

    def arrow(self, a, b, verb=None, verb_at=None, color="line"):
        self.add(f'<line x1="{f(a[0])}" y1="{f(a[1])}" x2="{f(b[0])}" y2="{f(b[1])}" style="stroke:var(--dg-{color})" '
                 f'stroke-width="2.5" marker-end="url(#dg-{self.name}-arrow)"/>')
        if verb:
            self.text(verb_at[0], verb_at[1], verb, 14, "muted", None, "middle")


# 1. The workflow — tiles. Approval is a raised tile: nothing is built before it.
def workflow():
    fg = Fig("workflow", 760, 330, "tiles",
             "Cinq étapes : vous demandez avec vos mots ; Claude rédige un plan ; vous l'approuvez ou demandez des corrections, qui le renvoient à Claude ; Claude le réalise tâche par tâche ; la modification est archivée et le plan reste avec le code. Rien n'est réalisé avant votre accord.")
    steps = [
        ("coral", "Vous", "Demander", ["avec vos mots"], 16),
        ("navy", "Claude", "Planifier", ["pourquoi, quoi,", "comment, tâches"], 16),
        ("coral", "Vous", "Approuver", ["ou demander", "des corrections"], 40),
        ("navy", "Claude", "Réaliser", ["tâche par tâche,", "testé"], 16),
        ("side", "", "Archiver", ["le plan reste", "avec le code"], 16),
    ]
    w, d = 50, 104
    step, ground = 148, 132  # horizontal step; y of the tiles' front-left edge midpoint line
    for i, (col, who, name, subs, h) in enumerate(steps):
        cx = 84 + i * step
        X = cx - C * (w - d) / 2
        Y = ground - S * (w + d) / 2
        fg.box(X, Y, w, d, h, right=col, tag=f"{i+1}", tag_size=20)
        ly = Y + S * (w + d) + 34
        fg.label(cx, ly, who or "Conservé", name, subs, "middle",
                 {"coral": "you-text", "navy": "claude"}.get(col, "muted"))
        if i < 4:
            ax = cx + C * (w + d) / 2 + 6
            fg.arrow((ax, ground), (cx + step - C * (w + d) / 2 - 6, ground))
    # Corrections send the plan back to Claude, and the gate after approval.
    x2, x3 = 84 + step, 84 + 2 * step
    fg.add(f'<path d="M{f(x3)},{f(ground-74)} C{f(x3-30)},{f(ground-106)} {f(x2+30)},{f(ground-106)} {f(x2)},{f(ground-58)}" '
           f'style="stroke:var(--dg-you);fill:none" stroke-width="2.5" marker-end="url(#dg-workflow-arrow-you)"/>')
    fg.text((x2 + x3) / 2, ground - 104, "corrections", 14, "you-text", 600, "middle")
    gx = x3 + step / 2
    fg.add(f'<line x1="{f(gx)}" y1="{f(ground-96)}" x2="{f(gx)}" y2="{f(ground+170)}" style="stroke:var(--dg-line)" stroke-width="1.5" stroke-dasharray="2 5"/>')
    fg.text(gx + 10, ground - 84, "rien n'est réalisé", 14, "muted", None, "start")
    fg.text(gx + 10, ground - 66, "avant votre accord", 14, "muted", None, "start")
    caption = ("Les cinq étapes : les étapes en corail sont les vôtres, celles en bleu sont celles de Claude. "
               "L'approbation est une marche : vos corrections renvoient le plan à Claude, et rien n'est réalisé avant votre accord.")
    return fg, caption


# 2. From a Jira ticket to a plan — rails, rising from left to right.
def jira():
    fg = Fig("jira", 760, 360, "rails",
             "D'un ticket Jira à un plan : vous demandez un plan pour le ticket PROJ-123 ; Claude lit le ticket dans Jira une seule fois, sans le modifier ; Claude écrit proposal.md, dont la première ligne cite le ticket.")
    a = (96, 330)            # start: your request
    b = (330, 195)           # Claude
    c = (570, 56)            # proposal.md
    fg.rail(a, (b[0] - 64, b[1] + 37), "you")
    fg.rail((b[0] + 50, b[1] - 29), (c[0] - 76, c[1] + 44), "claude")
    fg.dot(a, "you", True)
    fg.pill((a[0] + 92, a[1] - 53), "PROJ-123", "you")
    fg.label(a[0] + 150, a[1] - 16, "Vous", "« Prépare un plan", ["pour PROJ-123 »"], who_color="you-text")
    # Claude.
    w, d, h = 64, 80, 56
    fg.box(b[0] - C * (w - d) / 2 + 0, b[1] - S * (w + d) / 2 - 10 + h / 2, w, d, h, right="navy", tag="Claude")
    # Jira, outside the product: a dashed volume, read once.
    jx, jy = 120, 92
    fg.box(jx, jy, 70, 56, 18, right="side", tag="Jira", dashed=True)
    fg.label(jx - 70, 30, None, "Ticket PROJ-123", ["Mode sombre pour le", "tableau de bord · En cours"])
    jp = P(jx, jy, 70, 28, 9)
    fg.add(f'<line x1="{f(jp[0]+4)}" y1="{f(jp[1]+3)}" x2="{f(b[0]-40)}" y2="{f(b[1]-62)}" style="stroke:var(--dg-claude)" '
           f'stroke-width="2.5" stroke-dasharray="7 5" marker-end="url(#dg-jira-arrow-claude)"/>')
    fg.text(236, 196, "Claude le lit une fois,", 14, "muted", None, "end")
    fg.text(236, 214, "sans jamais le modifier", 14, "muted", None, "end")
    fg.label(b[0] + 70, b[1] + 20, "Claude", "écrit le plan", [], who_color="claude")
    # proposal.md: a sheet; its first line is the citation, written out.
    w, d, h = 70, 120, 8
    X, Y = c[0] + 10, c[1] - 30
    fg.box(X, Y, w, d, h, tag=None)
    for k in range(4):
        p1, p2 = P(X, Y, 14 + k * 13, d - 14, h), P(X, Y, 14 + k * 13, 14 + (k == 0) * 0 + 30 * (k > 1), h)
        fg.add(f'<line x1="{f(p1[0])}" y1="{f(p1[1])}" x2="{f(p2[0])}" y2="{f(p2[1])}" style="stroke:var(--dg-line)" '
               f'stroke-width="{2.5 if k == 0 else 1.5}" stroke-linecap="round"/>')
    fg.label(c[0] - 6, 182, None, "proposal.md", ["1re ligne :", "Source : ticket PROJ-123"])
    caption = ("D'un ticket Jira à un plan : vous nommez le ticket, Claude le lit une fois dans Jira (en pointillés, hors de Compagnon) "
               "sans le modifier, puis écrit le plan, dont la première ligne cite le ticket.")
    return fg, caption


# 3. Inside a plan — files, on the folder that contains them.
def plan():
    fg = Fig("plan", 760, 370, "files",
             "Dans un plan, le dossier _compagnon/changes/<nom>/ contient quatre fichiers, à lire dans l'ordre : 1, la proposition (proposal.md), le pourquoi et le quoi, pour tous ; 2, les spécifications (dossier specs/), ce que fera le produit, pour les testeurs ; 3, la conception (design.md), le comment et les risques, pour les développeurs ; 4, les tâches (tasks.md), chacune avec son test, pour Claude. La plupart des lecteurs s'arrêtent après le premier.")
    files = [
        ("proposal.md", "La proposition", ["le pourquoi et le quoi", "pour tous"]),
        ("specs/", "Les spécifications", ["ce que fera le produit", "pour les testeurs"]),
        ("design.md", "La conception", ["le comment, les risques", "pour les développeurs"]),
        ("tasks.md", "Les tâches", ["chacune avec son test", "pour Claude"]),
    ]
    # The folder: a low slab along the rising axis; the files lie on it in reading order.
    FX, FY = 384, 40
    fw, fd, fh = 80, 410, 14
    fg.box(FX, FY, fw, fd, fh, right="side", tag="dossier", tag_size=13)
    for i, (path, name, subs) in enumerate(files):
        v0 = fd - 14 - 84 - i * 100
        X, Y = P(FX, FY, 10, v0, fh)
        fg.box(X, Y, 58, 84, 6, right="side", tag=f"{i+1}", shadow=False, tag_size=15)
        for k in range(3):
            p1, p2 = P(X, Y, 12 + k * 12, 72, 6), P(X, Y, 12 + k * 12, 22 + (k == 2) * 20, 6)
            fg.add(f'<line x1="{f(p1[0])}" y1="{f(p1[1])}" x2="{f(p2[0])}" y2="{f(p2[1])}" style="stroke:var(--dg-line)" stroke-width="1.5" stroke-linecap="round"/>')
    fg.text(24, 334, "_compagnon/changes/&lt;nom&gt;/", 14, "ink", 600, mono=True)
    fg.text(24, 352, "le dossier du changement", 14, "muted")
    for i, (path, name, subs) in enumerate(files):
        y = 30 + i * 80 + (i > 0) * 18
        fg.add(f'<circle cx="514" cy="{y+6}" r="13" style="fill:var(--dg-bg);stroke:var(--dg-outline)" stroke-width="1.5"/>'
               f'<text x="514" y="{y+11}" text-anchor="middle" font-size="14" font-weight="700" style="fill:var(--dg-ink)">{i+1}</text>')
        fg.text(538, y + 12, name, 16, "ink", 600)
        fg.text(538, y + 31, subs[0], 14, "muted")
        fg.text(538, y + 49, f"{path} · {subs[1]}", 14, "muted")
        if i == 0:
            fg.text(538, y + 67, "la plupart s'arrêtent ici", 14, "ink", 600)
    caption = ("Dans un plan : quatre fichiers courts dans le dossier du changement, numérotés dans l'ordre de lecture, "
               "du pourquoi aux tâches. Le premier est pour tous ; plus on avance, plus c'est technique.")
    return fg, caption


# 4. The crate graph — a stack: each crate rests on what it depends on.
def crates():
    fg = Fig("crates", 760, 440, "stack",
             "Le graphe des modules, chaque module posé sur ceux dont il dépend : compagnon-cli, la coquille, sur compagnon-agents, la cible Claude Code, sur compagnon-engine, le disque via des ports, sur compagnon-core, pur, qui ne dépend de rien. compagnon-evals, en pointillés, hors du binaire, repose sur compagnon-core seulement.")
    X0, Y0 = 300, 208
    W, D, hc = 230, 190, 50
    fg.box(X0, Y0, W, D, hc, right="side", tag="socle")
    layers = [("compagnon-engine", "disque, via des ports"), ("compagnon-agents", "cible Claude Code"),
              ("compagnon-cli", "la coquille")]
    lw, lh, gap = 120, 40, 5
    z = hc
    for name, role in layers:
        z += gap
        X, Y = P(X0, Y0, 0, 0, z)
        fg.box(X, Y, lw, D, lh, right="side", tag=None, shadow=False)
        rx, ry = P(X, Y, lw, 0, lh / 2)
        fg.add(f'<line x1="{f(rx+8)}" y1="{f(ry)}" x2="{f(rx+36)}" y2="{f(ry)}" style="stroke:var(--dg-line)" stroke-width="1.5"/>')
        fg.text(rx + 44, ry - 2, name, 16, "ink", 600, mono=True)
        fg.text(rx + 44, ry + 17, role, 14, "muted")
        z += lh
    rx, ry = P(X0, Y0, W, 60, hc / 2)
    fg.add(f'<line x1="{f(rx+8)}" y1="{f(ry)}" x2="{f(rx+36)}" y2="{f(ry)}" style="stroke:var(--dg-line)" stroke-width="1.5"/>')
    fg.text(rx + 44, ry - 2, "compagnon-core", 16, "ink", 600, mono=True)
    fg.text(rx + 44, ry + 17, "pur, sans E/S · ne dépend de rien", 14, "muted")
    # compagnon-evals: outside the binary, on the core's free front part.
    ex, ey = P(X0, Y0, 146, 14, hc)
    fg.box(ex, ey, 64, 64, 30, right="side", tag=None, dashed=True, shadow=False)
    qx, qy = P(ex, ey, 64, 32, 15)
    fg.add(f'<line x1="{f(qx+8)}" y1="{f(qy)}" x2="{f(qx+36)}" y2="{f(qy)}" style="stroke:var(--dg-line)" stroke-width="1.5"/>')
    fg.text(qx + 44, qy - 2, "compagnon-evals", 16, "ink", 600, mono=True)
    fg.text(qx + 44, qy + 17, "hors du binaire", 14, "muted")
    caption = ("Le graphe des modules : chaque module repose sur ceux dont il dépend, jusqu'au socle compagnon-core, qui ne dépend de rien. "
               "compagnon-evals, en pointillés, est hors du binaire. Cargo refuse de compiler un cycle.")
    return fg, caption


TOKENS = {
    "light": {"bg": "#ffffff", "ink": "#00263a", "muted": "#4f6670", "line": "#567079",
              "you": "#e0421f", "you-text": "#c4361b", "claude": "#004c66",
              "top": "#ffffff", "front": "#f4f8f9", "side": "#e8eef1", "outline": "#00394d",
              "grid": "#e9eef0", "shadow": "#edf0f1",
              "coral": "#ff5331", "navy": "#004c66", "on-accent": "#00263a", "on-navy": "#ffffff"},
    "dark": {"bg": "#00394d", "ink": "#f2f7f8", "muted": "#b4c8cf", "line": "#a7c6d1",
             "you": "#ff8a70", "you-text": "#ffa390", "claude": "#7cc8e2",
             "top": "#0f526a", "front": "#0b4a61", "side": "#083f53", "outline": "#a7c6d1",
             "grid": "#0a4458", "shadow": "#00303f",
             "coral": "#ff5331", "navy": "#004c66", "on-accent": "#00263a", "on-navy": "#ffffff"},
}


def tokens(theme):
    return "\n".join(f"  --dg-{k}: {v};" for k, v in TOKENS[theme].items())


RULES = [
    ("Une couleur = un acteur", "Corail : vous. Bleu nuit : Claude. Les fichiers, modules et outils restent neutres."),
    ("Un pointillé = hors du produit", "Jira, compagnon-evals : ce qui n'est pas dans Compagnon lui-même."),
    ("Le texte qui compte est droit", "14 unités au moins. Les capitales inclinées sur les faces ne font que répéter."),
    ("Chaque liaison a un sens et un verbe", "Une flèche, et « lit », « écrit », « corrections »."),
    ("La hauteur veut dire quelque chose", "Une marche (l'approbation), un socle (ce dont on dépend), un dossier qui contient."),
    ("L'étiquette touche son objet", "Pas de longs traits de rappel."),
]


def page():
    figs = [("tiles", "Dalles au sol — les étapes dans l'ordre", workflow()),
            ("rails", "Rails — les flux et les cycles de vie", jira()),
            ("files", "Fichiers en volume — un plan, un dossier", plan()),
            ("stack", "Empilement — les couches et les dépendances", crates())]
    sections = []
    for fam, title, (fg, caption) in figs:
        pair = []
        for theme in ("light", "dark"):
            svg = fg.svg().replace(f'"dg-{fg.name}-', f'"dg-{fg.name}-{theme}-').replace(f'#dg-{fg.name}-', f'#dg-{fg.name}-{theme}-')
            pair.append(f'<div class="theme {theme}"><p class="tag">{"Clair" if theme == "light" else "Sombre"}</p>'
                        f'<figure class="diagram"><div class="scroll" tabindex="0" role="region" aria-label="Schéma, défilable">\n{svg}\n</div>\n'
                        f'<figcaption>{caption}</figcaption></figure></div>')
        sections.append(f'<section><h2><code>{fam}</code> {title}</h2><div class="pair">{"".join(pair)}</div></section>')
    rules = "".join(f"<li><strong>{a}.</strong> {b}</li>" for a, b in RULES)
    return f"""<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Schémas isométriques</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@500;600&family=IBM+Plex+Sans:wght@400;600;700&display=swap" rel="stylesheet">
<style>
:root {{ color-scheme: light; }}
body {{ margin: 0; background: #f4f6f7; color: #00263a; font-family: "IBM Plex Sans", system-ui, sans-serif; line-height: 1.5; }}
main {{ max-width: 1560px; margin: 0 auto; padding: 24px 16px 64px; }}
header h1 {{ margin: 0 0 4px; font-size: 1.6rem; }}
header p {{ margin: 0 0 8px; max-width: 76ch; color: #4f6670; }}
.rules {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr)); gap: 6px 24px; padding: 0; margin: 14px 0 0; list-style: none; }}
.rules li {{ border-left: 3px solid #004c66; padding: 2px 10px; color: #33494f; }}
.rules strong {{ color: #00263a; }}
section {{ margin-top: 36px; }}
h2 {{ font-size: 1.1rem; margin: 0 0 12px; }}
h2 code {{ background: #00394d; color: #fff; padding: 2px 8px; border-radius: 6px; font-size: .9em; margin-right: 6px; }}
.pair {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 640px), 1fr)); gap: 16px; }}
.theme {{ padding: 14px; border-radius: 14px; background: var(--dg-bg); color: var(--dg-ink); min-width: 0; }}
.tag {{ margin: 0 0 8px; font-size: .8rem; font-weight: 700; letter-spacing: .12em; text-transform: uppercase; color: var(--dg-muted); }}
.light {{
{tokens("light")}
}}
.dark {{
{tokens("dark")}
}}
figure.diagram {{ margin: 0; display: grid; gap: 10px; min-width: 0; }}
figure.diagram > .scroll {{ overflow-x: auto; background: var(--dg-bg); }}
figure.diagram > .scroll:focus-visible {{ outline: 3px solid var(--dg-claude); outline-offset: 2px; }}
figure.diagram svg {{ display: block; width: 100%; height: auto; min-width: 560px; }}
figure.diagram figcaption {{ font-size: .92em; color: var(--dg-muted); }}
figure.diagram text {{ font-family: inherit; }}
figure.diagram .mono {{ font-family: "IBM Plex Mono", ui-monospace, Menlo, Consolas, monospace; }}
figure.diagram .cap {{ text-transform: uppercase; letter-spacing: .14em; font-weight: 700; }}
</style>
</head>
<body>
<main>
<header>
<h1>Schémas isométriques — maquette v2</h1>
<p>Un schéma par famille, en thème clair et sombre, avec les textes de l'édition française. Cette version applique les critiques de trois experts (design d'information, illustration de marque, lecteurs débutants et accessibilité), résumées en six règles :</p>
<ul class="rules">{rules}</ul>
</header>
{"".join(sections)}
</main>
</body>
</html>
"""


if __name__ == "__main__":
    out = Path(__file__).with_name("index.html")
    out.write_text(page(), encoding="utf-8")
    print(out)
