#!/usr/bin/env python3
"""Builds the mockup of the isometric diagrams (index.html, next to this file).

The diagrams are written as plain SVG, as the chapters will hold them: every
face is a <rect> or <path> in a <g> carrying one of the fixed isometric
matrices, so that the output stays readable and editable by hand. This script
only does the arithmetic of the projection once, for the mockup.
"""

from pathlib import Path

C, S = 0.866, 0.5  # cos 30°, sin 30°


def f(x):
    return f"{x:.1f}".rstrip("0").rstrip(".")


def P(X, Y, u, v, z=0):
    """Screen point of the ground-relative point (u, v, z) of a volume at (X, Y)."""
    return (X + C * (u - v), Y + S * (u + v) - z)


def pts(*ps):
    return " ".join(f"{f(x)},{f(y)}" for x, y in ps)


class Fig:
    def __init__(self, name, w, h, family, label):
        self.name, self.w, self.h, self.family, self.label = name, w, h, family, label
        self.parts = []

    def add(self, s):
        self.parts.append(s)

    def svg(self):
        grid = (
            f'<defs><pattern id="dg-{self.name}-grid" width="34.64" height="20" patternUnits="userSpaceOnUse">'
            '<path d="M0,0 L34.64,20 M34.64,0 L0,20" style="stroke:var(--dg-grid)" stroke-width="1" fill="none"/>'
            f'</pattern><marker id="dg-{self.name}-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">'
            '<path d="M0,0 L10,5 L0,10 z" style="fill:var(--dg-line)"/></marker></defs>'
            f'<rect width="{self.w}" height="{self.h}" fill="url(#dg-{self.name}-grid)"/>'
        )
        return (
            f'<svg class="iso {self.family}" viewBox="0 0 {self.w} {self.h}" role="img" aria-label="{self.label}">\n'
            + grid
            + "\n"
            + "\n".join(self.parts)
            + "\n</svg>"
        )

    # A volume: top face, front-left face (along u), front-right face (along -v).
    def box(self, X, Y, w, d, h, top="top", left="side", right="side",
            left_text=None, right_text=None, top_text=None, shadow=True,
            dashed=False, cls="st"):
        out = [f'<g class="{cls}">']
        if shadow:
            k = h * 0.9 + 6
            out.append(
                f'<polygon points="{pts(P(X,Y,k,k*.25), P(X,Y,w+k,k*.25), P(X,Y,w+k,d+k*.25), P(X,Y,k,d+k*.25))}" style="fill:var(--dg-shadow)"/>'
            )
        dash = ' stroke-dasharray="5 4"' if dashed else ""
        stroke = f'style="fill:var(--dg-{{}});stroke:var(--dg-outline)" stroke-width="1.2" stroke-linejoin="round"{dash}'

        def face(kind, matrix, fw, fh, text, text_x, text_y):
            g = f'<g class="face {kind}" transform="matrix({matrix})"><rect width="{f(fw)}" height="{f(fh)}" {stroke.format(kind)}/>'
            if text:
                fill = {"coral": "on-accent", "yellow": "on-accent", "green": "on-accent",
                        "navy": "on-navy"}.get(kind, "ink")
                cls = "mono" if text.startswith("=") else "cap"
                g += f'<text x="{f(text_x)}" y="{f(text_y)}" class="{cls}" font-size="13" style="fill:var(--dg-{fill})">{text.lstrip("=")}</text>'
            return g + "</g>"

        out.append(face(top, f"0.866 0.5 -0.866 0.5 {f(X)} {f(Y-h)}", w, d, None, 0, 0))
        out.append(face(left, f"0.866 0.5 0 1 {f(X-C*d)} {f(Y+S*d-h)}", w, h, left_text, 8, h / 2 + 4.5))
        out.append(face(right, f"0.866 -0.5 0 1 {f(X+C*(w-d))} {f(Y+S*(w+d)-h)}", d, h, right_text, 8, h / 2 + 4.5))
        if top_text:
            out.append(top_text)
        out.append("</g>")
        self.add("".join(out))

    def text(self, x, y, s, size=13, color="muted", weight=None, anchor="middle", mono=False):
        w = f' font-weight="{weight}"' if weight else ""
        m = ' class="mono"' if mono else ""
        self.add(f'<text x="{f(x)}" y="{f(y)}" text-anchor="{anchor}" font-size="{size}"{w}{m} style="fill:var(--dg-{color})">{s}</text>')

    def pill(self, x, y, s, color, angle, filled=False, width=None, cls="cap"):
        width = width or (len(s) * 8.6 + 26)
        fill = f"var(--dg-{color})" if filled else "var(--dg-top)"
        tcolor = ("on-navy" if color == "navy" else "on-accent") if filled else ({"coral": "you-text", "navy": "claude", "rail-green": "ink"}[color])
        self.add(
            f'<g transform="translate({f(x)} {f(y)}) rotate({angle})"><rect x="{f(-width/2)}" y="-13" width="{f(width)}" height="26" rx="13" style="fill:{fill};stroke:var(--dg-{color})" stroke-width="2"/>'
            f'<text y="4.5" text-anchor="middle" class="{cls}" font-size="13" style="fill:var(--dg-{tcolor})">{s}</text></g>'
        )


# 1. The workflow — tiles.
def workflow():
    fg = Fig("workflow", 760, 250, "tiles",
             "Cinq étapes : vous demandez avec vos mots ; Claude rédige un plan ; vous l'approuvez ou demandez des corrections ; Claude le réalise tâche par tâche ; la modification est classée et le plan reste avec le code.")
    steps = [
        ("coral", "Vous", "Demander", ["avec vos mots"]),
        ("navy", "Claude", "Planifier", ["pourquoi, quoi,", "comment, tâches"]),
        ("coral", "Vous", "Approuver", ["ou demander des", "corrections"]),
        ("navy", "Claude", "Réaliser", ["tâche par tâche,", "testé"]),
        (None, "Conservé", "Classer", ["le plan reste", "avec le code"]),
    ]
    w, d, h = 102, 52, 18
    step = 147
    y0 = 58
    cy0 = y0 + S * (w + d) / 2 - h
    fg.add(f'<line x1="20" y1="{f(cy0+h)}" x2="740" y2="{f(cy0+h)}" style="stroke:var(--dg-line)" stroke-width="2" stroke-dasharray="2 6" stroke-linecap="round"/>')
    for i, (color, who, name, sub) in enumerate(steps):
        cx = 86 + i * step
        X = cx - C * (w - d) / 2
        fg.box(X, y0, w, d, h, left=color or "side", left_text=who, dashed=color is None)
        dot = f"var(--dg-{color})" if color else "var(--dg-line)"
        num = "on-navy" if color == "navy" else ("on-accent" if color else "top")
        fg.add(f'<circle cx="{f(cx)}" cy="{f(cy0)}" r="14" style="fill:{dot}"/><text x="{f(cx)}" y="{f(cy0+5)}" text-anchor="middle" class="mono" font-size="14" font-weight="700" style="fill:var(--dg-{num})">{i+1}</text>')
        ty = y0 + S * (w + d) + 36
        fg.text(cx, ty, name, 16, "ink", 600)
        for j, line in enumerate(sub):
            fg.text(cx, ty + 20 + j * 17, line, 13, "muted")
        if i < 4:
            ax = cx + C * (w + d) / 2 + 3
            fg.add(f'<line x1="{f(ax)}" y1="{f(cy0+h/2)}" x2="{f(cx+step-C*(w+d)/2-3)}" y2="{f(cy0+h/2)}" style="stroke:var(--dg-line)" stroke-width="2" marker-end="url(#dg-workflow-arrow)"/>')
    caption = ("Les cinq étapes : les dalles au bord corail sont les vôtres, celles au bord bleu sont celles de Claude, "
               "et celle en pointillés est conservée pour plus tard ; chaque bord porte son nom. Rien n'est réalisé avant l'étape 3.")
    return fg, caption


# 2. From a Jira ticket to a plan — rails.
def jira():
    fg = Fig("jira", 760, 320, "rails",
             "D'un ticket Jira à un plan : vous nommez le ticket PROJ-123 dans votre demande ; Claude lit le ticket une seule fois, en lecture seule ; Claude écrit proposal.md, dont la première ligne cite le ticket.")
    a, b, c = (168, 270), (380, 148), (592, 270)
    fg.add(f'<line x1="{a[0]}" y1="{a[1]}" x2="{b[0]}" y2="{b[1]}" style="stroke:var(--dg-you)" stroke-width="5" stroke-linecap="round"/>')
    fg.add(f'<line x1="{b[0]}" y1="{b[1]}" x2="{c[0]}" y2="{c[1]}" style="stroke:var(--dg-claude)" stroke-width="5" stroke-linecap="round"/>')
    for (x, y), col, full in [((a[0]+20, a[1]-11.5), "you", True), ((b[0]-36, b[1]+21), "you", False),
                              ((b[0]+36, b[1]+21), "claude", False), ((c[0]-20, c[1]-11.5), "claude", True)]:
        fill = f"var(--dg-{col})" if full else "var(--dg-top)"
        fg.add(f'<circle cx="{f(x)}" cy="{f(y)}" r="7" style="fill:{fill};stroke:var(--dg-{col})" stroke-width="3"/>')
    fg.pill(274, 209, "vous le nommez", "coral", -30)
    fg.pill(486, 209, "Claude écrit", "navy", 30, filled=True)
    # The ticket: its front corner on the rail's start.
    w, d, h = 80, 56, 14
    fg.box(a[0] - C * (w - d), a[1] - S * (w + d) + 0, w, d, h, left="yellow", left_text="Jira")
    fg.text(a[0] - 40, 118, "Ticket Jira", 15, "ink", 600)
    fg.text(a[0] - 40, 138, "PROJ-123", 14, "ink", mono=True)
    fg.text(a[0] - 40, 156, "Mode sombre pour le", 13)
    fg.text(a[0] - 40, 172, "tableau de bord · En cours", 13)
    # Claude, a cube whose front corner sits on the apex.
    w, d, h = 96, 44, 44
    fg.box(b[0] - C * (w - d), b[1] - S * (w + d), w, d, h, left="navy", left_text="Claude")
    fg.text(b[0] + 70, 40, "Le lit une fois", 15, "ink", 600, anchor="start")
    fg.text(b[0] + 70, 59, "en lecture seule", 13, anchor="start")
    # proposal.md, its left corner on the rail's end.
    w, d, h = 86, 64, 10
    X, Y = c[0] + C * d, c[1] - S * d
    fg.box(X, Y, w, d, h)
    for k in range(4):
        p1, p2 = P(X, Y, 12, 12 + k * 12, h), P(X, Y, 70 - (k == 0) * 20, 12 + k * 12, h)
        col = "you" if k == 0 else "line"
        fg.add(f'<line x1="{f(p1[0])}" y1="{f(p1[1])}" x2="{f(p2[0])}" y2="{f(p2[1])}" style="stroke:var(--dg-{col})" stroke-width="{3 if k == 0 else 2}" stroke-linecap="round"/>')
    fg.text(c[0] + 60, 118, "proposal.md", 15, "ink", 600, mono=True)
    fg.text(c[0] + 60, 138, "1re ligne :", 13)
    fg.text(c[0] + 60, 156, "Source : ticket PROJ-123", 13, "you-text", 600)
    caption = ("D'un ticket Jira à un plan : vous nommez le ticket (rail corail), Claude le lit une fois sans le modifier, "
               "puis écrit le plan (rail bleu), qui cite le ticket dès sa première ligne.")
    return fg, caption


# 3. Inside a plan — files.
def plan():
    fg = Fig("plan", 760, 290, "files",
             "Dans un plan, quatre fichiers dans l'ordre de lecture : la proposition (proposal.md) dit pourquoi et ce qui change, pour tous ; les spécifications (dossier specs/) disent ce que fera le produit, avec ses scénarios, pour les testeurs ; la conception (design.md) dit comment, avec ses choix et ses risques, pour les développeurs ; les tâches (tasks.md) listent le travail, chacune avec son test, pour Claude. La plupart des lecteurs s'arrêtent après le premier.")
    files = [
        ("La proposition", "le pourquoi et le quoi", "proposal.md", "pour tous", "yellow"),
        ("Les spécifications", "ce que fera le produit", "specs/", "pour les testeurs", "green"),
        ("La conception", "le comment, les risques", "design.md", "pour les développeurs", "side"),
        ("Les tâches", "chacune avec son test", "tasks.md", "pour Claude", "navy"),
    ]
    fg.pill(380, 34, "_compagnon/changes/&lt;nom&gt;/", "navy", 0, width=270, cls="mono")
    w, d, h = 96, 74, 14
    y0 = 66
    for i, (name, sub, path, who, col) in enumerate(files):
        cx = 95 + i * 190
        X = cx - C * (w - d) / 2
        fg.box(X, y0, w, d, h, left=col, left_text="=" + path)
        fold = [P(X, y0, w, 0, h), P(X, y0, w, 18, h), P(X, y0, w - 18, 0, h)]
        fg.add(f'<polygon points="{pts(*fold)}" style="fill:var(--dg-side);stroke:var(--dg-outline)" stroke-width="1.2" stroke-linejoin="round"/>')
        for k in range(3):
            p1, p2 = P(X, y0, 16, 20 + k * 15, h), P(X, y0, 70, 20 + k * 15, h)
            fg.add(f'<line x1="{f(p1[0])}" y1="{f(p1[1])}" x2="{f(p2[0])}" y2="{f(p2[1])}" style="stroke:var(--dg-line)" stroke-width="1.5" stroke-linecap="round"/>')
        ty = y0 + S * (w + d) + 36
        fg.text(cx, ty, name, 15, "ink", 600)
        fg.text(cx, ty + 19, sub, 13)
        fg.text(cx, ty + 37, who, 13, "you-text" if i == 0 else "muted", 600 if i == 0 else None)
        if i < 3:
            ax = cx + C * (w + d) / 2 + 2
            yy = y0 + S * (w + d) / 2
            fg.add(f'<line x1="{f(ax)}" y1="{f(yy)}" x2="{f(cx+190-C*(w+d)/2-2)}" y2="{f(yy)}" style="stroke:var(--dg-line)" stroke-width="2" marker-end="url(#dg-plan-arrow)"/>')
    caption = ("Dans un plan : quatre fichiers courts, à lire de gauche à droite, du pourquoi aux tâches. Le premier est pour tous — "
               "la plupart s'arrêtent là ; plus on va à droite, plus c'est technique.")
    return fg, caption


# 4. The crate graph — stack.
def crates():
    fg = Fig("crates", 760, 390, "stack",
             "Le graphe des modules, chaque module posé sur ceux dont il dépend : compagnon-cli, la coquille, dépend de compagnon-agents, compagnon-engine et compagnon-core ; compagnon-agents, la cible Claude Code, dépend de compagnon-engine et compagnon-core ; compagnon-engine, le disque via des ports, dépend de compagnon-core ; compagnon-core, pur, ne dépend d'aucun autre module ; compagnon-evals, l'évaluation des rôles, membre de l'espace de travail hors du binaire, dépend de compagnon-core seulement.")
    X, h = 130, 30
    Y0 = 150  # back corner, ground, of compagnon-core
    W, D = 340, 110
    fg.box(X, Y0, W, D, h, left="navy", left_text="pur, sans E/S")
    layers = [("side", "disque, via des ports"), ("side", "cible Claude Code"), ("coral", "la coquille")]
    lw = 236
    for i, (col, tag) in enumerate(layers):
        fg.box(X, Y0 - (i + 1) * h, lw, D, h - 2, left=col, left_text=tag, shadow=False)
    ex, ey = P(X, Y0, 262, 22, h)
    fg.box(ex, ey, 60, 64, 26, left="side", left_text="évals", dashed=True, shadow=False)
    lx = 560
    names = [("compagnon-cli", 3, "la coquille"), ("compagnon-agents", 2, "cible Claude Code"), ("compagnon-engine", 1, "disque, via des ports")]
    for k, (name, lev, _) in enumerate(names):
        px, py = P(X, Y0 - lev * h, lw, D / 2, h / 2 - 1)
        ty = 40 + k * 42
        fg.add(f'<path d="M{f(px)},{f(py)} L{lx-8},{f(ty-5)}" style="stroke:var(--dg-line)" stroke-width="1.5" fill="none"/>')
        fg.text(lx, ty, name, 15, "ink", 600, anchor="start", mono=True)
    qx, qy = P(ex, ey, 60, 32, 13)
    fg.add(f'<path d="M{f(qx)},{f(qy)} L{lx-8},{f(214)}" style="stroke:var(--dg-line)" stroke-width="1.5" fill="none" stroke-dasharray="3 4"/>')
    fg.text(lx, 219, "compagnon-evals", 15, "ink", 600, anchor="start", mono=True)
    fg.text(lx, 237, "jamais dans le binaire", 13, anchor="start")
    px, py = P(X, Y0, W, D * .75, h / 2)
    fg.add(f'<path d="M{f(px)},{f(py)} L{lx-8},{f(py)}" style="stroke:var(--dg-line)" stroke-width="1.5" fill="none"/>')
    fg.text(lx, py + 5, "compagnon-core", 15, "ink", 600, anchor="start", mono=True)
    fg.text(24, 372, "Chaque module repose sur ceux dont il dépend.", 13, anchor="start")
    caption = ("Le graphe des modules : chaque module repose sur ceux dont il dépend, jusqu'à compagnon-core, qui ne dépend d'aucun autre. "
               "compagnon-evals, en pointillés, ne fait pas partie du binaire. Cargo refuse de compiler un cycle.")
    return fg, caption


TOKENS = {
    "light": dict(bg="#ffffff", box="#f4f8f9", file="#ffffff", ink="#00263a", muted="#4f6670", line="#567079",
                  you="#e0421f", **{"you-text": "#c4361b", "on-you": "#1a0a05"}, claude="#004c66",
                  top="#ffffff", side="#e8eef1", outline="#00394d", grid="#e3eaed", shadow="#e3e8ea",
                  coral="#ff5331", yellow="#ffab03", green="#00c39b", navy="#004c66",
                  **{"on-accent": "#00263a", "on-navy": "#ffffff", "rail-green": "#00806a"}),
    "dark": dict(bg="#00394d", box="#0b4a61", file="#00394d", ink="#f2f7f8", muted="#b4c8cf", line="#a7c6d1",
                 you="#ff8a70", **{"you-text": "#ffa390", "on-you": "#1a0a05"}, claude="#7cc8e2",
                 top="#0b4a61", side="#06303f", outline="#a7c6d1", grid="#0d4357", shadow="#002f40",
                 coral="#ff8a70", yellow="#ffc145", green="#3fd9b6", navy="#7cc8e2",
                 **{"on-accent": "#1a0a05", "on-navy": "#1a0a05", "rail-green": "#3fd9b6"}),
}


def tokens(theme):
    return "\n".join(f"  --dg-{k}: {v};" for k, v in TOKENS[theme].items())


def page():
    figs = [("tiles", "Dalles au sol — les étapes dans l'ordre", workflow()),
            ("rails", "Rails — les flux et les cycles de vie", jira()),
            ("files", "Fichiers en volume — un plan, un dossier", plan()),
            ("stack", "Empilement — les couches et les dépendances", crates())]
    sections = []
    for fam, title, (fg, caption) in figs:
        pair = []
        for theme in ("light", "dark"):
            svg = fg.svg().replace(f'id="dg-{fg.name}-', f'id="dg-{fg.name}-{theme}-').replace(f'#dg-{fg.name}-', f'#dg-{fg.name}-{theme}-')
            pair.append(f'<div class="theme {theme}"><p class="tag">{"Clair" if theme == "light" else "Sombre"}</p>'
                        f'<figure class="diagram"><div class="scroll">\n{svg}\n</div>\n<figcaption>{caption}</figcaption></figure></div>')
        sections.append(f'<section><h2><code>{fam}</code> · {title}</h2><div class="pair">{"".join(pair)}</div></section>')
    return f"""<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Schémas isométriques</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=IBM+Plex+Sans:wght@400;600;700&display=swap" rel="stylesheet">
<style>
:root {{ color-scheme: light; }}
body {{ margin: 0; background: #f4f6f7; color: #00263a; font-family: "IBM Plex Sans", system-ui, sans-serif; line-height: 1.5; }}
main {{ max-width: 1560px; margin: 0 auto; padding: 24px 16px 64px; }}
header h1 {{ margin: 0 0 4px; font-size: 1.6rem; }}
header p {{ margin: 0 0 8px; max-width: 72ch; color: #4f6670; }}
section {{ margin-top: 36px; }}
h2 {{ font-size: 1.1rem; margin: 0 0 12px; }}
h2 code {{ background: #00394d; color: #fff; padding: 2px 8px; border-radius: 6px; font-size: .9em; }}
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
figure.diagram > .scroll {{ overflow-x: auto; border: 1px solid rgba(107, 133, 144, .35); border-radius: 14px; background: var(--dg-bg); padding: 12px; }}
figure.diagram svg {{ display: block; width: 100%; height: auto; min-width: 560px; }}
figure.diagram figcaption {{ font-size: .92em; color: var(--dg-muted); }}
figure.diagram text {{ font-family: inherit; }}
figure.diagram .mono {{ font-family: ui-monospace, "SF Mono", Menlo, Consolas, monospace; }}
figure.diagram .cap {{ text-transform: uppercase; letter-spacing: .12em; font-weight: 600; }}
@media (prefers-reduced-motion: no-preference) {{
  figure.diagram .st {{ transition: transform .2s ease; }}
  figure.diagram .st:hover {{ transform: translateY(-3px); }}
}}
</style>
</head>
<body>
<main>
<header>
<h1>Schémas isométriques — maquette</h1>
<p>Un schéma par famille, en thème clair et sombre, avec les couleurs exactes du plan <code>isometric-diagrams</code>. Les textes sont ceux de l'édition française ; les noms restent droits, seules les étiquettes en capitales suivent les faces.</p>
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
