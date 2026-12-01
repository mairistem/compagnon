#!/usr/bin/env python3
"""Builds the mockup of the documentation's illustrated diagrams (index.html, next to this file).

Version 4: flat, colourful cartoon drawings, after the owner asked for diagrams
"more colourful, more graphic, like real drawings, not necessarily isometric",
with Claude in its own colour.

Colour rules:
- Claude is terracotta (#D97757, Claude's own colour), drawn as a friendly
  round character with a spark;
- you are Mairistem navy blue;
- other readers are grey; yellow and green colour objects and the background,
  and carry no meaning of their own;
- dashed means outside Compagnon.
Text that carries meaning is upright, at 14 units or more, and the
aria-label names every step in reading order.
"""

import math
from pathlib import Path


def f(x):
    return f"{x:.1f}".rstrip("0").rstrip(".")


SK = 'stroke:var(--dg-stroke)" stroke-width="2.5" stroke-linejoin="round" stroke-linecap="round'


class Pic:
    def __init__(self, name, w, h, aria):
        self.name, self.w, self.h, self.aria = name, w, h, aria
        self.top = 0
        self.parts = []

    def add(self, s):
        self.parts.append(s)

    # Background.
    def blob(self, cx, cy, rx, ry, tone, rot=0):
        self.add(f'<ellipse cx="{f(cx)}" cy="{f(cy)}" rx="{f(rx)}" ry="{f(ry)}" transform="rotate({rot} {f(cx)} {f(cy)})" '
                 f'style="fill:var(--dg-blob-{tone})"/>')

    def road(self, d, width=26):
        self.add(f'<path d="{d}" style="fill:none;stroke:var(--dg-road)" stroke-width="{width}" stroke-linecap="round"/>'
                 f'<path d="{d}" style="fill:none;stroke:var(--dg-bg)" stroke-width="2.5" stroke-dasharray="10 12" stroke-linecap="round"/>')

    def ground(self, cx, cy, rx):
        self.add(f'<ellipse cx="{f(cx)}" cy="{f(cy)}" rx="{f(rx)}" ry="{f(rx*.18)}" style="fill:var(--dg-shade)"/>')

    # Characters.
    def person(self, x, y, who="you", s=1.0, arm="down", look=0):
        """A person standing with feet at (x, y). who: you (navy), reader (grey)."""
        top = {"you": "you", "reader": "reader"}[who]
        g = f'<g transform="translate({f(x)} {f(y)}) scale({s})">'
        g += '<ellipse cx="0" cy="0" rx="22" ry="5" style="fill:var(--dg-shade)"/>'
        g += f'<path d="M-9,-2 V-26 M9,-2 V-26" style="fill:none;{SK}" stroke-width="7"/>'
        g += '<path d="M-9,-2 V-26 M9,-2 V-26" style="fill:none;stroke:var(--dg-legs)" stroke-width="4"/>'
        g += f'<path d="M-20,-24 C-20,-56 20,-56 20,-24 Z" style="fill:var(--dg-{top});{SK}"/>'
        if arm == "up":
            g += f'<path d="M16,-44 Q30,-56 30,-72" style="fill:none;{SK}" stroke-width="7"/><path d="M16,-44 Q30,-56 30,-72" style="fill:none;stroke:var(--dg-{top})" stroke-width="4"/>'
            g += f'<circle cx="30" cy="-74" r="5" style="fill:var(--dg-skin);{SK}"/>'
        elif arm == "front":
            g += f'<path d="M16,-42 Q30,-38 36,-46" style="fill:none;{SK}" stroke-width="7"/><path d="M16,-42 Q30,-38 36,-46" style="fill:none;stroke:var(--dg-{top})" stroke-width="4"/>'
            g += f'<circle cx="38" cy="-47" r="5" style="fill:var(--dg-skin);{SK}"/>'
        g += f'<circle cx="0" cy="-66" r="16" style="fill:var(--dg-skin);{SK}"/>'
        g += f'<path d="M-16,-68 C-16,-90 16,-90 16,-68 C10,-76 -2,-78 -16,-68 Z" style="fill:var(--dg-hair);{SK}"/>'
        g += f'<circle cx="{-5+look}" cy="-64" r="2" style="fill:var(--dg-stroke)"/><circle cx="{5+look}" cy="-64" r="2" style="fill:var(--dg-stroke)"/>'
        g += f'<path d="M{-4+look},-58 Q{look},-55 {4+look},-58" style="fill:none;stroke:var(--dg-stroke)" stroke-width="1.8" stroke-linecap="round"/>'
        self.add(g + "</g>")

    def claude(self, x, y, s=1.0, prop=None):
        """Claude: a round terracotta character with a spark above its head, feet at (x, y)."""
        g = f'<g transform="translate({f(x)} {f(y)}) scale({s})">'
        g += '<ellipse cx="0" cy="0" rx="26" ry="6" style="fill:var(--dg-shade)"/>'
        g += f'<path d="M-10,-2 V-14 M10,-2 V-14" style="fill:none;{SK}" stroke-width="7"/><path d="M-10,-2 V-14 M10,-2 V-14" style="fill:none;stroke:var(--dg-claude-dark)" stroke-width="4"/>'
        g += f'<rect x="-27" y="-66" width="54" height="56" rx="24" style="fill:var(--dg-claude);{SK}"/>'
        g += f'<ellipse cx="-10" cy="-42" rx="6" ry="8" style="fill:var(--dg-skin);{SK}" stroke-width="2"/><ellipse cx="10" cy="-42" rx="6" ry="8" style="fill:var(--dg-skin);{SK}" stroke-width="2"/>'
        g += '<circle cx="-9" cy="-40" r="3" style="fill:var(--dg-stroke)"/><circle cx="11" cy="-40" r="3" style="fill:var(--dg-stroke)"/>'
        g += '<path d="M-7,-26 Q0,-21 7,-26" style="fill:none;stroke:var(--dg-stroke)" stroke-width="2" stroke-linecap="round"/>'
        g += f'<path d="M0,-66 V-76" style="fill:none;{SK}"/>'
        sp = " ".join(f"{f(r*math.cos(a*math.pi/6))},{f(-86+r*math.sin(a*math.pi/6))}" for a, r in ((a, 13 if a % 2 == 0 else 5) for a in range(12)))
        g += f'<polygon points="{sp}" style="fill:var(--dg-claude);{SK}" stroke-width="2"/>'
        if prop == "laptop":
            g += (f'<path d="M-40,-14 L-34,-40 H6 L0,-14 Z" style="fill:var(--dg-screen);{SK}"/>'
                  f'<path d="M-48,-14 H8" style="{SK}" stroke-width="5"/>'
                  '<path d="M-30,-32 h10 M-31,-26 h18 M-32,-20 h8" style="stroke:var(--dg-term)" stroke-width="2.5" stroke-linecap="round"/>')
        if prop == "glass":
            g += (f'<circle cx="34" cy="-40" r="12" style="fill:var(--dg-glass);{SK}"/>'
                  f'<path d="M26,-31 L16,-20" style="{SK}" stroke-width="5"/>')
        if prop == "hat":
            g += f'<path d="M-24,-60 C-24,-84 24,-84 24,-60 Z" style="fill:var(--dg-yellow);{SK}"/><path d="M-30,-60 H30" style="{SK}" stroke-width="4"/>'
        self.add(g + "</g>")

    # Objects.
    def doc(self, x, y, w=54, h=68, rot=0, first=None, tone="paper", num=None):
        """A document with a folded corner, top-left at (x, y)."""
        k = 14
        g = f'<g transform="rotate({rot} {f(x+w/2)} {f(y+h/2)})">'
        g += (f'<path d="M{f(x)},{f(y)} H{f(x+w-k)} L{f(x+w)},{f(y+k)} V{f(y+h)} H{f(x)} Z" style="fill:var(--dg-{tone});{SK}"/>'
              f'<path d="M{f(x+w-k)},{f(y)} V{f(y+k)} H{f(x+w)}" style="fill:var(--dg-fold);{SK}"/>')
        n_lines = max(2, min(6, int((h - 30) / 10)))
        for i in range(n_lines):
            yy = y + 24 + i * 10
            col = "claude" if (first and i == 0) else "doc-line"
            g += f'<path d="M{f(x+9)},{f(yy)} H{f(x+w-10-(i == n_lines-1)*12)}" style="stroke:var(--dg-{col})" stroke-width="{3.5 if first and i == 0 else 2.5}" stroke-linecap="round"/>'
        if num:
            g += f'<text x="{f(x+9)}" y="{f(y+17)}" font-size="14" font-weight="700" style="fill:var(--dg-paper-ink)">{num}</text>'
        self.add(g + "</g>")

    def bubble(self, x, y, lines, tail):
        w = max(len(s) for s in lines) * 7.6 + 28
        h = len(lines) * 20 + 16
        tx, ty = tail
        bx = min(max(tx - 8, x + 16), x + w - 34)
        txt = "".join(f'<text x="{f(x+14)}" y="{f(y+26+i*20)}" font-size="14" font-weight="600" style="fill:var(--dg-paper-ink)">{s}</text>'
                      for i, s in enumerate(lines))
        self.add(f'<path d="M{f(x+14)},{f(y)} H{f(x+w-14)} Q{f(x+w)},{f(y)} {f(x+w)},{f(y+14)} V{f(y+h-14)} Q{f(x+w)},{f(y+h)} {f(x+w-14)},{f(y+h)} '
                 f'H{f(bx+18)} L{f(tx)},{f(ty)} L{f(bx)},{f(y+h)} H{f(x+14)} Q{f(x)},{f(y+h)} {f(x)},{f(y+h-14)} V{f(y+14)} Q{f(x)},{f(y)} {f(x+14)},{f(y)} Z" '
                 f'style="fill:var(--dg-paper);{SK}"/>{txt}')

    def arrow(self, d, tone="line", label=None, at=None, color=None, dashed=False):
        da = ' stroke-dasharray="8 7"' if dashed else ""
        self.add(f'<path d="{d}" style="fill:none;stroke:var(--dg-{tone})" stroke-width="3" stroke-linecap="round"{da} '
                 f'marker-end="url(#dg-{self.name}-tip-{tone})"/>')
        if label:
            self.text(at[0], at[1], label, 14, color or "muted", 600, "middle")

    def badge(self, x, y, n, who):
        fill = {"you": "you", "claude": "claude"}.get(who, "reader")
        ink = {"you": "on-you", "claude": "on-claude"}.get(who, "paper-ink")
        self.add(f'<circle cx="{f(x)}" cy="{f(y)}" r="15" style="fill:var(--dg-{fill});{SK}"/>'
                 f'<text x="{f(x)}" y="{f(y+5.5)}" text-anchor="middle" font-size="15" font-weight="700" style="fill:var(--dg-{ink})">{n}</text>')

    def text(self, x, y, s, size=14, color="muted", weight=None, anchor="start", mono=False):
        w = f' font-weight="{weight}"' if weight else ""
        m = ' class="mono"' if mono else ""
        self.add(f'<text x="{f(x)}" y="{f(y)}" text-anchor="{anchor}" font-size="{size}"{w}{m} style="fill:var(--dg-{color})">{s}</text>')

    def step(self, x, y, n, who, name, sub):
        """An upright step label: a numbered badge, who acts, the name and a line."""
        self.badge(x, y, n, who)
        w, c = {"you": ("Vous", "you-text"), "claude": ("Claude", "claude-text")}.get(who, ("", "muted"))
        yy = y + 38
        if w:
            self.text(x, yy, w.upper(), 12, c, 700, "middle")
            yy += 19
        self.text(x, yy, name, 16, "ink", 700, "middle")
        self.text(x, yy + 19, sub, 14, "muted", None, "middle")

    def svg(self):
        n = self.name
        tips = "".join(f'<marker id="dg-{n}-tip-{t}" viewBox="0 0 10 10" refX="7" refY="5" markerWidth="5" markerHeight="5" '
                       f'orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" style="fill:var(--dg-{t})"/></marker>'
                       for t in ("line", "you", "claude"))
        return (f'<svg class="drawn" viewBox="0 {self.top} {self.w} {self.h - self.top}" role="img" aria-label="{self.aria}">\n'
                f'<defs>{tips}</defs>\n' + "\n".join(self.parts) + "\n</svg>")


# 1. The journey of a change.
def workflow():
    p = Pic("workflow", 760, 400,
            "Le parcours d'une modification, en cinq étapes : 1, vous demandez avec vos mots, par exemple « Ajoute un mode sombre » ; 2, Claude rédige le plan, quatre fichiers ; 3, vous l'approuvez d'un tampon, ou vous demandez des corrections qui le renvoient à Claude ; une barrière : rien ne passe sans votre accord ; 4, Claude le réalise, bloc par bloc, chaque tâche testée ; 5, la modification est archivée et le plan reste avec le code.")
    p.top = 62
    p.blob(120, 170, 120, 90, "a", -10)
    p.blob(400, 150, 140, 80, "b", 8)
    p.blob(660, 180, 110, 90, "c", -6)
    p.road("M10,262 C80,240 120,262 170,256 S300,226 380,250 S520,272 580,252 S700,232 750,250", 28)
    # 1. You ask.
    p.person(80, 248, "you", 1.0, "up")
    p.bubble(20, 108, ["« Ajoute un", "mode sombre »"], (78, 168))
    # 2. Claude plans.
    p.doc(220, 150, 40, 52, -10)
    p.doc(250, 140, 40, 52, 6)
    p.doc(196, 170, 40, 52, -4)
    p.claude(244, 254, 1.0, "laptop")
    # Corrections go back.
    p.arrow("M378,150 C350,96 300,94 268,124", "you", "corrections", (322, 84), "you-text")
    # 3. You approve: a big stamp.
    p.doc(354, 176, 58, 72, -6)
    p.add('<g transform="rotate(-14 384 214)"><rect x="362" y="200" width="46" height="24" rx="5" style="fill:none;stroke:var(--dg-ok)" stroke-width="3"/>'
          '<text x="385" y="218" text-anchor="middle" font-size="14" font-weight="700" style="fill:var(--dg-ok)">OK</text></g>')
    p.person(436, 252, "you", 1.0, "front", 2)
    # The barrier.
    p.add(f'<rect x="478" y="198" width="10" height="58" rx="3" style="fill:var(--dg-paper);{SK}"/>'
          f'<g transform="rotate(-4 483 204)"><rect x="482" y="196" width="78" height="14" rx="4" style="fill:var(--dg-paper);{SK}"/>'
          + "".join(f'<rect x="{490+i*18}" y="197.5" width="9" height="11" style="fill:var(--dg-you)"/>' for i in range(4)) + "</g>")
    p.text(520, 138, "rien ne passe", 14, "ink", 700, "middle")
    p.text(520, 156, "sans votre accord", 14, "ink", 700, "middle")
    # 4. Claude builds.
    for (bx, by, t) in ((584, 214, "yellow"), (614, 214, "green"), (598, 186, "paper")):
        p.add(f'<rect x="{bx}" y="{by}" width="28" height="28" rx="4" style="fill:var(--dg-{t});{SK}"/>')
    p.claude(662, 254, 0.95, "hat")
    p.add(f'<circle cx="612" cy="166" r="11" style="fill:var(--dg-green);{SK}"/><path d="M606,166 l4,4 l8,-8" style="fill:none;stroke:var(--dg-paper-ink)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>')
    # 5. Filed away.
    p.doc(710, 182, 32, 40, 8)
    p.add(f'<path d="M694,206 H752 V252 H694 Z" style="fill:var(--dg-yellow);{SK}"/><path d="M690,198 H756 V210 H690 Z" style="fill:var(--dg-yellow);{SK}"/>'
          f'<rect x="712" y="222" width="22" height="10" rx="2" style="fill:var(--dg-paper);{SK}" stroke-width="2"/>')
    # Labels.
    for x, n, who, name, sub in ((80, 1, "you", "Demander", "avec vos mots"), (232, 2, "claude", "Planifier", "quatre fichiers"),
                                 (400, 3, "you", "Approuver", "ou corriger"), (604, 4, "claude", "Réaliser", "tâche par tâche"),
                                 (712, 5, None, "Archiver", "le plan reste")):
        p.step(x, 296, n, who, name, sub)
    cap = ("Le parcours d'une modification : en bleu nuit, ce que vous faites ; en terracotta, ce que fait Claude. "
           "Après votre tampon, et seulement après, Claude réalise.")
    return p, cap


# 2. From a Jira ticket to a plan.
def jira():
    p = Pic("jira", 760, 400,
            "D'un ticket Jira à un plan : vous dites à Claude « Prépare un plan pour PROJ-123 » ; Claude lit le ticket PROJ-123 dans Jira, hors de Compagnon, une seule fois et sans le modifier ; Claude écrit proposal.md, dont la première ligne cite le ticket.")
    p.top = 40
    p.blob(130, 230, 130, 110, "a", 0)
    p.blob(380, 140, 120, 100, "b", 0)
    p.blob(630, 240, 130, 110, "c", 0)
    # Jira: a cloud, dashed, outside Compagnon, holding the ticket.
    p.add('<path d="M300,120 C280,120 274,92 298,86 C300,58 340,52 352,74 C364,54 404,58 404,86 C428,88 428,120 404,120 Z" '
          'style="fill:var(--dg-bg);stroke:var(--dg-line)" stroke-width="2.5" stroke-dasharray="7 6" stroke-linejoin="round"/>')
    p.text(352, 106, "Jira", 16, "ink", 700, "middle")
    p.add(f'<g transform="rotate(-6 470 100)"><rect x="430" y="78" width="104" height="48" rx="6" style="fill:var(--dg-yellow);{SK}"/>'
          '<text x="442" y="100" font-size="14" font-weight="700" class="mono" style="fill:var(--dg-paper-ink)">PROJ-123</text>'
          '<path d="M442,112 h70" style="stroke:var(--dg-paper-ink)" stroke-width="2.5" stroke-linecap="round"/></g>')
    p.text(552, 92, "Mode sombre pour le", 14)
    p.text(552, 110, "tableau de bord · En cours", 14)
    # You.
    p.person(110, 330, "you", 1.1, "up")
    p.bubble(40, 170, ["« Prépare un plan", "pour PROJ-123 »"], (112, 232))
    p.arrow("M168,300 C210,300 250,300 296,300", "you", "vous demandez", (232, 288), "you-text")
    # Claude, reading with a magnifying glass.
    p.claude(360, 330, 1.15, "glass")
    p.arrow("M440,134 C440,170 420,196 400,220", "claude", None, dashed=True)
    p.text(448, 178, "lu une fois,", 14, "muted")
    p.text(448, 196, "jamais modifié", 14, "muted")
    # proposal.md.
    p.arrow("M430,300 C480,300 520,300 564,296", "claude", "Claude écrit", (498, 288), "claude-text")
    p.doc(580, 196, 110, 140, 3, first=True)
    p.text(635, 366, "proposal.md", 16, "ink", 700, "middle", True)
    p.text(635, 386, "1re ligne : Source : ticket PROJ-123", 14, "muted", None, "middle")
    cap = ("D'un ticket Jira à un plan : vous nommez le ticket, Claude le lit une fois dans Jira (en pointillés : hors de Compagnon) "
           "sans le modifier, puis écrit le plan, dont la première ligne, en terracotta, cite le ticket.")
    return p, cap


# 3. Inside a plan.
def plan():
    p = Pic("plan", 760, 420,
            "Dans un plan, le dossier _compagnon/changes/<nom>/ contient quatre fichiers, à lire dans l'ordre, chacun avec son lecteur : 1, la proposition (proposal.md), le pourquoi et le quoi, pour tous ; 2, les spécifications (specs/), ce que fera le produit, pour les testeurs ; 3, la conception (design.md), le comment et les risques, pour les développeurs ; 4, les tâches (tasks.md), chacune avec son test, pour Claude. La plupart des lecteurs s'arrêtent après le premier.")
    # The folder, open, behind the files.
    p.add(f'<path d="M30,70 H200 L222,48 H330 L352,70 H730 V250 H30 Z" style="fill:var(--dg-yellow);{SK}"/>')
    p.text(46, 98, "_compagnon/changes/&lt;nom&gt;/", 14, "paper-ink", 700, mono=True)
    rows = [("La proposition", "pour tous", "proposal.md"),
            ("Les spécifications", "pour les testeurs", "specs/"),
            ("La conception", "pour les développeurs", "design.md"),
            ("Les tâches", "pour Claude", "tasks.md")]
    for i, (a, c, path) in enumerate(rows):
        x = 70 + i * 172
        p.doc(x, 112, 92, 104, (-4, 2, -2, 4)[i], num=str(i + 1))
        p.text(x + 46, 240, path, 13, "paper-ink", 600, "middle", True)
    # The readers, in front.
    p.blob(380, 322, 380, 62, "b", 0)
    p.person(86, 346, "you", 0.85, "down", 1)
    p.person(122, 350, "reader", 0.85, "down", -1)
    p.person(156, 346, "reader", 0.85, "up")
    p.person(288, 350, "reader", 0.9, "front")
    p.add(f'<rect x="310" y="298" width="16" height="22" rx="2" style="fill:var(--dg-paper);{SK}" stroke-width="2"/>')
    p.person(458, 350, "reader", 0.9, "down", 2)
    p.add(f'<rect x="482" y="300" width="38" height="26" rx="3" style="fill:var(--dg-screen);{SK}" stroke-width="2"/>'
          f'<path d="M476,328 H526" style="{SK}" stroke-width="4"/>'
          '<path d="M488,308 h10 M488,314 h18 M488,320 h7" style="stroke:var(--dg-term)" stroke-width="2" stroke-linecap="round"/>')
    p.claude(632, 352, 0.85)
    for i, (a, c, path) in enumerate(rows):
        x = 116 + i * 172
        p.text(x, 384, a, 15, "ink", 700, "middle")
        p.text(x, 402, c, 14, {0: "you-text", 3: "claude-text"}.get(i, "muted"), 600 if i in (0, 3) else None, "middle")
    p.text(730, 30, "La plupart s'arrêtent après le premier.", 14, "ink", 700, "end")
    cap = ("Dans un plan : quatre fichiers courts dans le dossier du changement, numérotés dans l'ordre de lecture, chacun avec son lecteur. "
           "Le premier est pour tous, vous compris ; le dernier est pour Claude.")
    return p, cap


# 4. The crate graph.
def crates():
    p = Pic("crates", 760, 420,
            "Le graphe des modules, comme une maison dont chaque étage repose sur ceux dont il dépend : compagnon-cli, la coquille, sous le toit ; compagnon-agents, la cible Claude Code ; compagnon-engine, le disque via des ports ; compagnon-core, pur, en fondation, qui ne dépend de rien. compagnon-evals, une cabane en pointillés hors du binaire, repose sur compagnon-core seulement.")
    p.blob(270, 230, 250, 170, "b", 0)
    p.ground(240, 372, 230)
    # Foundation.
    p.add(f'<rect x="40" y="300" width="420" height="66" rx="6" style="fill:var(--dg-found);{SK}"/>')
    for i in range(6):
        p.add(f'<path d="M{86+i*58},300 V366" style="stroke:var(--dg-stroke)" stroke-width="1.5" opacity=".35"/>')
    # Floors.
    floors = [("compagnon-engine", "disque, via des ports", "green"), ("compagnon-agents", "cible Claude Code", "paper"),
              ("compagnon-cli", "la coquille", "yellow")]
    y = 300
    for name, role, tone in floors:
        y -= 58
        p.add(f'<rect x="190" y="{y}" width="230" height="56" rx="4" style="fill:var(--dg-{tone});{SK}"/>')
        for k in range(4):
            p.add(f'<rect x="{208+k*52}" y="{y+14}" width="26" height="26" rx="3" style="fill:var(--dg-window);{SK}" stroke-width="2"/>')
        p.add(f'<path d="M428,{y+28} H460" style="stroke:var(--dg-line)" stroke-width="2"/>')
        p.text(468, y + 26, name, 16, "ink", 700, mono=True)
        p.text(468, y + 45, role, 14)
    # Roof, and Claude on it.
    p.add(f'<path d="M176,{y} L305,{y-70} L434,{y} Z" style="fill:var(--dg-roof);{SK}"/>')
    p.claude(305, y - 30, 0.7)
    # Cabin.
    p.add('<path d="M58,300 V258 L94,234 L130,258 V300 Z" style="fill:var(--dg-bg);stroke:var(--dg-line)" stroke-width="2.5" stroke-dasharray="6 5" stroke-linejoin="round"/>')
    p.add('<path d="M94,226 V206" style="stroke:var(--dg-line)" stroke-width="2"/>')
    p.text(24, 178, "compagnon-evals", 16, "ink", 700, mono=True)
    p.text(24, 197, "cabane, hors du binaire", 14)
    p.add('<path d="M468,336 H520" style="stroke:var(--dg-line)" stroke-width="2"/>')
    p.text(528, 332, "compagnon-core", 16, "ink", 700, mono=True)
    p.text(528, 351, "fondation · ne dépend de rien", 14)
    cap = ("Le graphe des modules, comme une maison : chaque étage repose sur ceux dont il dépend, jusqu'à la fondation compagnon-core, "
           "qui ne dépend de rien. La cabane compagnon-evals, en pointillés, est hors du binaire. Cargo refuse de compiler un cycle.")
    return p, cap


TOKENS = {
    "light": {"bg": "#ffffff", "ink": "#00263a", "muted": "#4f6670", "line": "#567079", "stroke": "#00263a",
              "you": "#004c66", "you-text": "#004c66", "on-you": "#ffffff",
              "claude": "#d97757", "claude-dark": "#a94e30", "claude-text": "#a94e30", "on-claude": "#00263a",
              "reader": "#c9d6db", "skin": "#ffffff", "hair": "#00263a", "legs": "#00394d",
              "paper": "#ffffff", "paper-ink": "#00263a", "fold": "#e8eef1", "doc-line": "#a7b8bf",
              "yellow": "#ffc94d", "green": "#3fd9b6", "found": "#a7b8bf", "window": "#e3f4fb", "roof": "#ff5331",
              "screen": "#00263a", "term": "#3fd9b6", "glass": "#e3f4fb", "ok": "#004c66",
              "road": "#eef2f4", "shade": "#e3e9ec",
              "blob-a": "#fff3d6", "blob-b": "#e6f7f2", "blob-c": "#fde8e1"},
    "dark": {"bg": "#00394d", "ink": "#f2f7f8", "muted": "#b4c8cf", "line": "#a7c6d1", "stroke": "#00263a",
             "you": "#7cc8e2", "you-text": "#7cc8e2", "on-you": "#00263a",
             "claude": "#d97757", "claude-dark": "#a94e30", "claude-text": "#f0b49a", "on-claude": "#00263a",
             "reader": "#c9d6db", "skin": "#ffffff", "hair": "#00263a", "legs": "#00263a",
             "paper": "#ffffff", "paper-ink": "#00263a", "fold": "#e8eef1", "doc-line": "#a7b8bf",
             "yellow": "#ffc94d", "green": "#3fd9b6", "found": "#a7b8bf", "window": "#e3f4fb", "roof": "#ff5331",
             "screen": "#00263a", "term": "#3fd9b6", "glass": "#e3f4fb", "ok": "#004c66",
             "road": "#0b4a61", "shade": "#002f40",
             "blob-a": "#0b4a61", "blob-b": "#0a4458", "blob-c": "#0d4a5c"},
}


def tokens(theme):
    return "\n".join(f"  --dg-{k}: {v};" for k, v in TOKENS[theme].items())


def page():
    figs = [("Le parcours", workflow()), ("Du ticket Jira au plan", jira()),
            ("Dans un plan", plan()), ("Le graphe des modules", crates())]
    sections = []
    for title, (pc, cap) in figs:
        pair = []
        for theme in ("light", "dark"):
            svg = pc.svg().replace(f'"dg-{pc.name}-', f'"dg-{pc.name}-{theme}-').replace(f'#dg-{pc.name}-', f'#dg-{pc.name}-{theme}-')
            pair.append(f'<div class="theme {theme}"><p class="tag">{"Clair" if theme == "light" else "Sombre"}</p>'
                        f'<figure class="diagram"><div class="scroll" tabindex="0" role="region" aria-label="Schéma, défilable">\n{svg}\n</div>\n'
                        f'<figcaption>{cap}</figcaption></figure></div>')
        sections.append(f'<section><h2>{title}</h2><div class="pair">{"".join(pair)}</div></section>')
    return f"""<!doctype html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Schémas illustrés</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link href="https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@500;600;700&family=IBM+Plex+Sans:wght@400;600;700&display=swap" rel="stylesheet">
<style>
:root {{ color-scheme: light; }}
body {{ margin: 0; background: #f4f6f7; color: #00263a; font-family: "IBM Plex Sans", system-ui, sans-serif; line-height: 1.5; }}
main {{ max-width: 1560px; margin: 0 auto; padding: 24px 16px 64px; }}
header h1 {{ margin: 0 0 4px; font-size: 1.6rem; }}
header p {{ margin: 0 0 8px; max-width: 80ch; color: #4f6670; }}
.legend {{ display: flex; flex-wrap: wrap; gap: 8px 22px; margin: 10px 0 0; padding: 0; list-style: none; color: #33494f; }}
.legend i {{ display: inline-block; width: 14px; height: 14px; border-radius: 50%; border: 2px solid #00263a; vertical-align: -2px; margin-right: 6px; }}
section {{ margin-top: 36px; }}
h2 {{ font-size: 1.1rem; margin: 0 0 12px; }}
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
figure.diagram > .scroll:focus-visible {{ outline: 3px solid var(--dg-you); outline-offset: 2px; }}
figure.diagram svg {{ display: block; width: 100%; height: auto; min-width: 560px; }}
figure.diagram figcaption {{ font-size: .92em; color: var(--dg-muted); }}
figure.diagram text {{ font-family: inherit; }}
figure.diagram .mono {{ font-family: "IBM Plex Mono", ui-monospace, Menlo, Consolas, monospace; }}
</style>
</head>
<body>
<main>
<header>
<h1>Schémas illustrés — maquette v4, dessins cartoon</h1>
<p>Des dessins à plat, colorés, avec des personnages : Claude a sa propre couleur, le terracotta, et une étincelle au-dessus de la tête ; vous êtes en bleu nuit Mairistem ; les autres lecteurs sont en gris. Le jaune, le vert et le corail colorent les objets et le décor sans rien signifier, et le pointillé marque ce qui est hors de Compagnon.</p>
<ul class="legend"><li><i style="background:#004c66"></i>Vous</li><li><i style="background:#d97757"></i>Claude</li><li><i style="background:#c9d6db"></i>Autres lecteurs</li></ul>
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
