#!/usr/bin/env python3
"""Builds the mockup of the documentation's illustrated diagrams (index.html, next to this file).

Version 5: pastoral animated-film scenery — layered hills, big clouds, a
country path, round trees, a cottage — after the owner asked for a more
stylised cartoon, "like Ghibli". Only the general mood is borrowed: no
character, place or design from any film is reproduced.

- Claude is a small terracotta creature (#D97757, Claude's own colour) with a
  spark; you wear navy blue; other people are grey.
- The light theme is a summer day; the dark theme is the same scene at night.
- Labels are painted on wooden signs, so their contrast does not depend on
  the scenery; text that carries meaning is upright, at 14 units or more.
- Shapes are flat layers, with no gradient, blur or filter, as the docs spec
  requires.
"""

import math
from pathlib import Path


def f(x):
    return f"{x:.1f}".rstrip("0").rstrip(".")


SK = 'stroke:var(--dg-stroke)" stroke-width="2.2" stroke-linejoin="round" stroke-linecap="round'


class Pic:
    def __init__(self, name, w, h, aria):
        self.name, self.w, self.h, self.aria = name, w, h, aria
        self.parts = []

    def add(self, s):
        self.parts.append(s)

    # Scenery.
    def sky(self, sun=(660, 70)):
        self.add(f'<rect width="{self.w}" height="{self.h}" style="fill:var(--dg-sky)"/>')
        x, y = sun
        self.add(f'<circle cx="{x}" cy="{y}" r="44" style="fill:var(--dg-halo)"/><circle cx="{x}" cy="{y}" r="30" style="fill:var(--dg-sun)"/>'
                 f'<circle cx="{x+11}" cy="{y-7}" r="25" style="fill:var(--dg-moon-cut)"/>')
        for (sx, sy, r) in ((60, 40, 1.6), (140, 90, 1.2), (250, 30, 1.8), (330, 80, 1.2), (430, 36, 1.5), (520, 96, 1.2),
                            (590, 26, 1.6), (720, 130, 1.3), (200, 120, 1), (470, 120, 1)):
            self.add(f'<circle cx="{sx}" cy="{sy}" r="{r}" style="fill:var(--dg-star)"/>')

    def cloud(self, x, y, s=1.0):
        g = f'<g transform="translate({f(x)} {f(y)}) scale({s})">'
        g += ('<path d="M-70,22 C-86,22 -88,0 -68,-2 C-70,-26 -40,-34 -28,-18 C-20,-46 22,-48 28,-20 C40,-34 70,-28 66,-4 '
              'C86,-4 88,22 68,22 Z" style="fill:var(--dg-cloud)"/>')
        g += '<path d="M-70,22 C-60,12 -40,14 -30,18 C-14,8 14,8 30,16 C44,10 62,12 68,22 Z" style="fill:var(--dg-cloud-shade)"/>'
        self.add(g + "</g>")

    def layer(self, d, tone):
        self.add(f'<path d="{d}" style="fill:var(--dg-{tone})"/>')

    def tree(self, x, y, s=1.0):
        g = f'<g transform="translate({f(x)} {f(y)}) scale({s})">'
        g += '<ellipse cx="4" cy="0" rx="34" ry="7" style="fill:var(--dg-ground-shade)"/>'
        g += '<path d="M-5,0 C-4,-20 -6,-34 -2,-48 H6 C8,-34 6,-20 7,0 Z" style="fill:var(--dg-trunk)"/>'
        for (cx, cy, r, t) in ((-22, -62, 24, "tree-dark"), (20, -60, 26, "tree-dark"), (0, -86, 32, "tree"),
                               (-24, -70, 20, "tree"), (24, -70, 20, "tree"), (-6, -96, 18, "tree-light")):
            g += f'<circle cx="{cx}" cy="{cy}" r="{r}" style="fill:var(--dg-{t})"/>'
        self.add(g + "</g>")

    def flowers(self, pts):
        for (x, y, t) in pts:
            self.add(f'<circle cx="{x}" cy="{y}" r="2.6" style="fill:var(--dg-{t})"/>')

    def cottage(self, x, y, s=1.0):
        """A small cottage, its door at (x, y)."""
        g = f'<g transform="translate({f(x)} {f(y)}) scale({s})">'
        g += '<ellipse cx="6" cy="2" rx="58" ry="8" style="fill:var(--dg-ground-shade)"/>'
        g += f'<path d="M-44,0 V-46 H44 V0 Z" style="fill:var(--dg-wall);{SK}"/>'
        g += f'<path d="M-54,-44 L0,-86 L54,-44 Z" style="fill:var(--dg-roof);{SK}"/>'
        g += f'<path d="M24,-70 V-90 H34 V-62" style="fill:var(--dg-wall);{SK}"/>'
        g += f'<path d="M-10,0 V-26 Q0,-34 10,-26 V0 Z" style="fill:var(--dg-wood);{SK}"/>'
        g += f'<rect x="-36" y="-36" width="16" height="14" rx="2" style="fill:var(--dg-window);{SK}"/>'
        g += f'<rect x="20" y="-36" width="16" height="14" rx="2" style="fill:var(--dg-window);{SK}"/>'
        self.add(g + "</g>")

    def path(self, d, w=30):
        self.add(f'<path d="{d}" style="fill:none;stroke:var(--dg-path-edge)" stroke-width="{w+6}" stroke-linecap="round"/>'
                 f'<path d="{d}" style="fill:none;stroke:var(--dg-path)" stroke-width="{w}" stroke-linecap="round"/>')

    # Characters.
    def person(self, x, y, who="you", s=1.0, arm=None, look=0):
        coat = {"you": "you", "reader": "reader"}[who]
        g = f'<g transform="translate({f(x)} {f(y)}) scale({s})">'
        g += '<ellipse cx="2" cy="0" rx="16" ry="4" style="fill:var(--dg-ground-shade)"/>'
        g += f'<path d="M-6,-1 V-14 M6,-1 V-14" style="fill:none;{SK}" stroke-width="5.5"/><path d="M-6,-1 V-14 M6,-1 V-14" style="fill:none;stroke:var(--dg-legs)" stroke-width="3"/>'
        g += f'<path d="M-15,-12 C-16,-34 -10,-44 0,-44 C10,-44 16,-34 15,-12 Z" style="fill:var(--dg-{coat});{SK}"/>'
        if arm == "up":
            g += f'<path d="M12,-34 Q22,-44 22,-56" style="fill:none;{SK}" stroke-width="6"/><path d="M12,-34 Q22,-44 22,-56" style="fill:none;stroke:var(--dg-{coat})" stroke-width="3.2"/>'
            g += f'<circle cx="22" cy="-58" r="4" style="fill:var(--dg-skin);{SK}" stroke-width="1.8"/>'
        if arm == "front":
            g += f'<path d="M12,-32 Q22,-28 27,-34" style="fill:none;{SK}" stroke-width="6"/><path d="M12,-32 Q22,-28 27,-34" style="fill:none;stroke:var(--dg-{coat})" stroke-width="3.2"/>'
            g += f'<circle cx="29" cy="-35" r="4" style="fill:var(--dg-skin);{SK}" stroke-width="1.8"/>'
        g += f'<circle cx="0" cy="-56" r="14" style="fill:var(--dg-skin);{SK}"/>'
        g += f'<path d="M-14,-58 C-15,-76 15,-76 14,-58 C9,-66 2,-63 -1,-68 C-4,-62 -9,-64 -14,-58 Z" style="fill:var(--dg-hair);{SK}"/>'
        g += f'<ellipse cx="{-7+look}" cy="-50" rx="3.2" ry="2" style="fill:var(--dg-cheek)"/><ellipse cx="{7+look}" cy="-50" rx="3.2" ry="2" style="fill:var(--dg-cheek)"/>'
        g += f'<circle cx="{-4.5+look}" cy="-55" r="1.8" style="fill:var(--dg-stroke)"/><circle cx="{4.5+look}" cy="-55" r="1.8" style="fill:var(--dg-stroke)"/>'
        self.add(g + "</g>")

    def claude(self, x, y, s=1.0, prop=None):
        """Claude: a small round terracotta creature with a spark, feet at (x, y)."""
        g = f'<g transform="translate({f(x)} {f(y)}) scale({s})">'
        g += '<ellipse cx="2" cy="0" rx="22" ry="5" style="fill:var(--dg-ground-shade)"/>'
        g += f'<path d="M-18,-2 C-26,-24 -20,-50 0,-50 C20,-50 26,-24 18,-2 Z" style="fill:var(--dg-claude);{SK}"/>'
        g += '<path d="M-10,-6 C-12,-18 -6,-26 0,-26 C6,-26 12,-18 10,-6 Z" style="fill:var(--dg-claude-belly)"/>'
        g += f'<ellipse cx="-7" cy="-34" rx="4.2" ry="5.2" style="fill:var(--dg-skin);{SK}" stroke-width="1.6"/><ellipse cx="7" cy="-34" rx="4.2" ry="5.2" style="fill:var(--dg-skin);{SK}" stroke-width="1.6"/>'
        g += '<circle cx="-6.5" cy="-33" r="2.2" style="fill:var(--dg-stroke)"/><circle cx="7.5" cy="-33" r="2.2" style="fill:var(--dg-stroke)"/>'
        g += '<ellipse cx="-12" cy="-26" rx="3" ry="1.8" style="fill:var(--dg-cheek)"/><ellipse cx="12" cy="-26" rx="3" ry="1.8" style="fill:var(--dg-cheek)"/>'
        g += f'<path d="M0,-50 Q2,-58 0,-62" style="fill:none;{SK}" stroke-width="2"/>'
        sp = " ".join(f"{f(r*math.cos(a*math.pi/6))},{f(-70+r*math.sin(a*math.pi/6))}" for a, r in ((a, 10 if a % 2 == 0 else 4) for a in range(12)))
        g += f'<polygon points="{sp}" style="fill:var(--dg-spark);{SK}" stroke-width="1.6"/>'
        if prop == "glass":
            g += f'<circle cx="26" cy="-30" r="9" style="fill:var(--dg-glass);{SK}"/><path d="M20,-23 L13,-15" style="{SK}" stroke-width="4"/>'
        if prop == "hat":
            g += f'<path d="M-17,-44 C-17,-62 17,-62 17,-44 Z" style="fill:var(--dg-yellow);{SK}"/><path d="M-22,-44 H22" style="{SK}" stroke-width="3.5"/>'
        self.add(g + "</g>")

    # Objects.
    def paper(self, x, y, w=30, h=38, rot=0, first=False):
        g = f'<g transform="rotate({rot} {f(x+w/2)} {f(y+h/2)})"><rect x="{f(x)}" y="{f(y)}" width="{w}" height="{h}" rx="2" style="fill:var(--dg-paper);{SK}" stroke-width="1.8"/>'
        for i in range(int((h - 10) / 7)):
            col = "claude" if first and i == 0 else "doc-line"
            g += f'<path d="M{f(x+5)},{f(y+8+i*7)} H{f(x+w-6-(i % 3)*4)}" style="stroke:var(--dg-{col})" stroke-width="{2.6 if first and i == 0 else 1.8}" stroke-linecap="round"/>'
        self.add(g + "</g>")

    def bubble(self, x, y, lines, tail):
        w = max(len(s) for s in lines) * 7.4 + 26
        h = len(lines) * 19 + 14
        tx, ty = tail
        bx = min(max(tx - 8, x + 16), x + w - 32)
        txt = "".join(f'<text x="{f(x+13)}" y="{f(y+24+i*19)}" font-size="14" font-weight="600" style="fill:var(--dg-sign-ink)">{s}</text>'
                      for i, s in enumerate(lines))
        self.add(f'<path d="M{f(x+16)},{f(y)} H{f(x+w-16)} Q{f(x+w)},{f(y)} {f(x+w)},{f(y+16)} V{f(y+h-16)} Q{f(x+w)},{f(y+h)} {f(x+w-16)},{f(y+h)} '
                 f'H{f(bx+16)} L{f(tx)},{f(ty)} L{f(bx)},{f(y+h)} H{f(x+16)} Q{f(x)},{f(y+h)} {f(x)},{f(y+h-16)} V{f(y+16)} Q{f(x)},{f(y)} {f(x+16)},{f(y)} Z" '
                 f'style="fill:var(--dg-paper);{SK}"/>{txt}')

    def sign(self, x, y, n, who, name, sub, w=134):
        """A wooden signpost; its plank is centred on x, its top at y."""
        fill = {"you": "you", "claude": "claude"}.get(who, "reader")
        ink = {"you": "on-you", "claude": "on-claude"}.get(who, "sign-ink")
        wc = {"you": "you-sign", "claude": "claude-sign"}.get(who, "sign-muted")
        wl = {"you": "vous", "claude": "Claude"}.get(who)
        g = f'<path d="M{f(x)},{f(y+50)} V{f(y+70)}" style="{SK}" stroke-width="6"/><path d="M{f(x)},{f(y+50)} V{f(y+70)}" style="stroke:var(--dg-wood)" stroke-width="3.5"/>'
        g += f'<rect x="{f(x-w/2)}" y="{f(y)}" width="{w}" height="54" rx="7" style="fill:var(--dg-sign);{SK}"/>'
        g += f'<circle cx="{f(x-w/2+18)}" cy="{f(y+18)}" r="11" style="fill:var(--dg-{fill});{SK}" stroke-width="1.8"/>'
        g += f'<text x="{f(x-w/2+18)}" y="{f(y+22.5)}" text-anchor="middle" font-size="13" font-weight="700" style="fill:var(--dg-{ink})">{n}</text>'
        g += f'<text x="{f(x-w/2+36)}" y="{f(y+23)}" font-size="15" font-weight="700" style="fill:var(--dg-sign-ink)">{name}</text>'
        g += (f'<text x="{f(x-w/2+12)}" y="{f(y+44)}" font-size="14" style="fill:var(--dg-sign-muted)">'
              + (f'<tspan font-weight="700" style="fill:var(--dg-{wc})">{wl}</tspan> · ' if wl else "") + f'{sub}</text>')
        self.add(g)

    def arrow(self, d, tone, label=None, at=None, color=None, dashed=True):
        da = ' stroke-dasharray="2 7"' if dashed else ""
        self.add(f'<path d="{d}" style="fill:none;stroke:var(--dg-{tone})" stroke-width="3.2" stroke-linecap="round"{da} '
                 f'marker-end="url(#dg-{self.name}-tip-{tone})"/>')
        if label:
            self.add(f'<text x="{f(at[0])}" y="{f(at[1])}" text-anchor="middle" font-size="14" font-weight="700" style="fill:var(--dg-{color})">{label}</text>')

    def svg(self):
        n = self.name
        tips = "".join(f'<marker id="dg-{n}-tip-{t}" viewBox="0 0 10 10" refX="6" refY="5" markerWidth="5" markerHeight="5" '
                       f'orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" style="fill:var(--dg-{t})"/></marker>'
                       for t in ("sky-you", "sky-claude", "line"))
        return (f'<svg class="drawn" viewBox="0 0 {self.w} {self.h}" role="img" aria-label="{self.aria}">\n'
                f'<defs>{tips}</defs>\n' + "\n".join(self.parts) + "\n</svg>")


def countryside(p, far, mid, near):
    p.sky()
    p.cloud(150, 70, 1.0)
    p.cloud(430, 50, 0.8)
    p.cloud(560, 120, 0.55)
    p.layer(far, "hill-far")
    p.layer(mid, "hill-mid")
    p.layer(near, "meadow")


# 1. The journey of a change, along a country path.
def workflow():
    p = Pic("workflow", 760, 470,
            "Le parcours d'une modification, le long d'un chemin de campagne, en cinq étapes : 1, devant votre maison, vous demandez avec vos mots, par exemple « Ajoute un mode sombre » ; 2, sous un arbre, Claude rédige le plan ; 3, à la barrière, vous approuvez le plan d'un tampon, ou vous demandez des corrections qui le renvoient à Claude : rien ne passe sans votre accord ; 4, Claude réalise, bloc par bloc ; 5, le plan est rangé dans la grange, avec le code.")
    countryside(p,
                "M0,200 C110,168 210,186 320,166 S560,140 760,176 V470 H0 Z",
                "M0,246 C150,214 270,240 410,220 S640,204 760,230 V470 H0 Z",
                "M0,300 C170,280 360,304 520,288 S700,280 760,290 V470 H0 Z")
    p.tree(700, 214, 0.7)
    p.tree(560, 222, 0.55)
    p.path("M-10,352 C90,340 150,350 230,342 S380,318 470,326 S620,312 770,300", 30)
    p.flowers([(40, 392, "yellow"), (66, 400, "flower"), (300, 380, "yellow"), (330, 372, "flower"), (510, 368, "yellow"),
               (600, 360, "flower"), (720, 350, "yellow"), (150, 310, "flower"), (420, 300, "yellow")])
    # 1. Home.
    p.cottage(70, 330, 0.9)
    p.person(120, 352, "you", 1.0, "up")
    # 2. Under the tree.
    p.tree(258, 330, 1.25)
    p.add(f'<rect x="262" y="314" width="50" height="8" rx="2" style="fill:var(--dg-wood);{SK}" stroke-width="1.8"/>'
          f'<path d="M268,322 V342 M306,322 V342" style="{SK}" stroke-width="3"/>')
    p.paper(270, 292, 22, 26, -8)
    p.paper(288, 288, 22, 26, 7)
    p.claude(246, 344, 1.0)
    # Corrections go back, through the sky.
    p.arrow("M392,238 C372,170 320,166 290,194", "sky-you", "corrections", (346, 160), "sky-you")
    # 3. The gate.
    p.paper(352, 296, 30, 36, -6)
    p.add('<g transform="rotate(-12 366 316)"><rect x="352" y="308" width="30" height="15" rx="3" style="fill:none;stroke:var(--dg-ok)" stroke-width="2.4"/>'
          '<text x="367" y="320" text-anchor="middle" font-size="11" font-weight="700" style="fill:var(--dg-ok)">OK</text></g>')
    p.person(404, 336, "you", 1.0, "front", 1)
    p.add(f'<path d="M446,340 V284 M500,334 V278" style="{SK}" stroke-width="7"/><path d="M446,340 V284 M500,334 V278" style="stroke:var(--dg-wood)" stroke-width="4.5"/>'
          f'<path d="M446,296 L500,290 M446,316 L500,310 M446,296 L500,310" style="{SK}" stroke-width="6"/><path d="M446,296 L500,290 M446,316 L500,310 M446,296 L500,310" style="stroke:var(--dg-wood)" stroke-width="3.5"/>')
    p.add(f'<g transform="rotate(-3 473 262)"><rect x="410" y="248" width="126" height="28" rx="5" style="fill:var(--dg-sign);{SK}"/>'
          '<text x="473" y="267" text-anchor="middle" font-size="13" font-weight="700" style="fill:var(--dg-sign-ink)">sans votre accord</text></g>')
    p.add('<text x="473" y="240" text-anchor="middle" font-size="14" font-weight="700" style="fill:var(--dg-sky-ink)">rien ne passe</text>')
    # 4. Building.
    for (bx, by, t) in ((540, 298, "yellow"), (562, 298, "stone"), (551, 278, "paper")):
        p.add(f'<rect x="{bx}" y="{by}" width="20" height="20" rx="3" style="fill:var(--dg-{t});{SK}" stroke-width="1.8"/>')
    p.claude(600, 322, 0.95, "hat")
    # 5. The barn.
    p.add(f'<g transform="translate(700 300)"><path d="M-34,0 V-38 H34 V0 Z" style="fill:var(--dg-barn);{SK}"/>'
          f'<path d="M-42,-36 L0,-66 L42,-36 Z" style="fill:var(--dg-roof);{SK}"/>'
          f'<path d="M-12,0 V-24 H12 V0 Z" style="fill:var(--dg-wood);{SK}"/><path d="M-12,-24 L12,0 M12,-24 L-12,0" style="{SK}" stroke-width="1.6"/>'
          f'<circle cx="0" cy="-46" r="6" style="fill:var(--dg-window);{SK}" stroke-width="1.8"/></g>')
    p.paper(668, 286, 18, 22, -14)
    p.bubble(24, 186, ["« Ajoute un", "mode sombre »"], (118, 276))
    # Signs.
    for x, n, who, name, sub in ((84, 1, "you", "Demander", "vos mots"), (232, 2, "claude", "Planifier", "le plan"),
                                 (380, 3, "you", "Approuver", "ou corriger"), (528, 4, "claude", "Réaliser", "pas à pas"),
                                 (676, 5, None, "Archiver", "dans la grange")):
        p.sign(x, 392, n, who, name, sub, 140)
    cap = ("Le parcours d'une modification, le long d'un chemin : en bleu nuit, ce que vous faites ; en terracotta, ce que fait Claude. "
           "À la barrière, rien ne passe sans votre accord.")
    return p, cap


# 2. From a Jira ticket to a plan.
def jira():
    p = Pic("jira", 760, 450,
            "D'un ticket Jira à un plan : vous dites à Claude « Prépare un plan pour PROJ-123 » ; un oiseau de papier apporte le ticket PROJ-123 depuis Jira, un nuage hors de Compagnon : Claude le lit une seule fois, sans le modifier ; Claude écrit proposal.md, dont la première ligne cite le ticket.")
    countryside(p,
                "M0,210 C140,180 240,200 360,182 S580,160 760,190 V450 H0 Z",
                "M0,256 C160,226 300,250 440,232 S660,220 760,240 V450 H0 Z",
                "M0,306 C180,290 380,312 540,298 S700,292 760,300 V450 H0 Z")
    p.path("M-10,356 C120,346 220,350 330,344 S520,332 600,330 S700,326 770,322", 28)
    p.tree(40, 300, 0.8)
    p.flowers([(60, 396, "yellow"), (210, 390, "flower"), (470, 380, "yellow"), (690, 372, "flower"), (300, 320, "yellow")])
    # Jira, far away, outside Compagnon: a dashed cloud.
    p.add('<g transform="translate(300 74)"><path d="M-70,22 C-86,22 -88,0 -68,-2 C-70,-26 -40,-34 -28,-18 C-20,-46 22,-48 28,-20 C40,-34 70,-28 66,-4 '
          'C86,-4 88,22 68,22 Z" style="fill:var(--dg-sky);stroke:var(--dg-sky-ink)" stroke-width="2.2" stroke-dasharray="6 6" stroke-linejoin="round"/>'
          '<text x="0" y="10" text-anchor="middle" font-size="16" font-weight="700" style="fill:var(--dg-sky-ink)">Jira</text></g>')
    # A paper bird carrying the ticket down to Claude.
    p.arrow("M372,92 C430,110 450,170 420,236", "sky-claude", None)
    p.add(f'<g transform="translate(440 150) rotate(18)"><path d="M-18,0 L18,-6 L4,4 Z" style="fill:var(--dg-paper);{SK}" stroke-width="1.8"/>'
          f'<path d="M-18,0 L4,4 L-2,14 Z" style="fill:var(--dg-fold);{SK}" stroke-width="1.8"/></g>')
    p.add(f'<g transform="rotate(-6 470 196)"><rect x="452" y="180" width="86" height="34" rx="4" style="fill:var(--dg-yellow);{SK}"/>'
          '<text x="462" y="202" font-size="13" font-weight="700" class="mono" style="fill:var(--dg-sign-ink)">PROJ-123</text></g>')
    p.add('<text x="560" y="166" font-size="14" font-weight="700" style="fill:var(--dg-sky-ink)">lu une fois,</text>'
          '<text x="560" y="184" font-size="14" font-weight="700" style="fill:var(--dg-sky-ink)">jamais modifié</text>')
    # You.
    p.person(130, 352, "you", 1.1, "up")
    p.bubble(60, 210, ["« Prépare un plan", "pour PROJ-123 »"], (134, 276))
    # Claude, reading.
    p.claude(390, 344, 1.1, "glass")
    # proposal.md, open on a stand.
    p.add(f'<path d="M640,342 V300 M626,342 H654" style="{SK}" stroke-width="5"/><path d="M640,342 V300" style="stroke:var(--dg-wood)" stroke-width="3"/>')
    p.add(f'<path d="M590,300 Q615,288 640,298 Q665,288 690,300 V246 Q665,234 640,244 Q615,234 590,246 Z" style="fill:var(--dg-paper);{SK}"/>'
          f'<path d="M640,244 V298" style="{SK}" stroke-width="1.6"/>'
          '<path d="M598,256 Q615,250 632,254" style="stroke:var(--dg-claude);fill:none" stroke-width="3" stroke-linecap="round"/>'
          + "".join(f'<path d="M{598 if k < 4 else 648},{266+(k % 4)*9} Q{615 if k < 4 else 665},{260+(k % 4)*9} {632 if k < 4 else 682},{264+(k % 4)*9}" style="stroke:var(--dg-doc-line);fill:none" stroke-width="1.8" stroke-linecap="round"/>' for k in range(8)))
    p.arrow("M440,316 C500,300 540,290 576,282", "sky-claude", None, dashed=True)
    for x, n, who, name, sub in ((140, 1, "you", "Demander", "PROJ-123"), (390, 2, "claude", "Lire Jira", "une fois"),
                                 (640, 3, "claude", "Écrire", "proposal.md")):
        p.sign(x, 376, n, who, name, sub, 176)
    cap = ("D'un ticket Jira à un plan : vous nommez le ticket ; un oiseau de papier l'apporte depuis Jira (le nuage en pointillés, hors de Compagnon) ; "
           "Claude le lit une fois sans le modifier, puis écrit le plan, dont la première ligne, en terracotta, cite le ticket.")
    return p, cap


TOKENS = {
    "light": {"bg": "#ffffff", "ink": "#00263a", "muted": "#4f6670", "line": "#567079", "stroke": "#00263a",
              "sky": "#e4f3f8", "sky-ink": "#00263a", "sky-you": "#004c66", "sky-claude": "#a94e30",
              "sun": "#ffd36b", "halo": "#fbecc0", "moon-cut": "transparent", "star": "#e4f3f8",
              "cloud": "#ffffff", "cloud-shade": "#d3e8ef",
              "hill-far": "#c7e6dc", "hill-mid": "#a6d8c2", "meadow": "#86cba7", "ground-shade": "#6db58f",
              "path": "#f6e8c8", "path-edge": "#e5d2a8",
              "tree": "#4fa77f", "tree-dark": "#3a8a66", "tree-light": "#74c39b", "trunk": "#8a5a3c",
              "flower": "#ff8a70", "yellow": "#ffc94d", "stone": "#c9d6db",
              "you": "#004c66", "on-you": "#ffffff", "reader": "#c9d6db", "legs": "#00394d",
              "claude": "#d97757", "claude-belly": "#eaa486", "on-claude": "#00263a", "spark": "#ffc94d",
              "skin": "#fff7ee", "hair": "#3b2a22", "cheek": "#f6b6a4",
              "paper": "#ffffff", "fold": "#e8eef1", "doc-line": "#a7b8bf", "glass": "#e3f4fb", "ok": "#004c66",
              "wall": "#fff7e6", "roof": "#4b6b7a", "barn": "#e9c9a3", "wood": "#b98559", "window": "#bfe3f0",
              "sign": "#fff7e6", "sign-ink": "#00263a", "sign-muted": "#4f6670", "you-sign": "#004c66", "claude-sign": "#a94e30"},
    "dark": {"bg": "#00394d", "ink": "#f2f7f8", "muted": "#b4c8cf", "line": "#a7c6d1", "stroke": "#00263a",
             "sky": "#00394d", "sky-ink": "#f2f7f8", "sky-you": "#7cc8e2", "sky-claude": "#f0b49a",
             "sun": "#f4f1d0", "halo": "#0b4a61", "moon-cut": "#00394d", "star": "#f2f7f8",
             "cloud": "#1a5568", "cloud-shade": "#134a5c",
             "hill-far": "#0c4c5c", "hill-mid": "#0d5a5c", "meadow": "#11695b", "ground-shade": "#0b5248",
             "path": "#3f7178", "path-edge": "#2f5f66",
             "tree": "#167c64", "tree-dark": "#0f624f", "tree-light": "#219174", "trunk": "#5a3b28",
             "flower": "#ff8a70", "yellow": "#ffc94d", "stone": "#a7b8bf",
             "you": "#7cc8e2", "on-you": "#00263a", "reader": "#c9d6db", "legs": "#00263a",
             "claude": "#d97757", "claude-belly": "#eaa486", "on-claude": "#00263a", "spark": "#ffc94d",
             "skin": "#fff7ee", "hair": "#3b2a22", "cheek": "#f6b6a4",
             "paper": "#ffffff", "fold": "#e8eef1", "doc-line": "#a7b8bf", "glass": "#e3f4fb", "ok": "#004c66",
             "wall": "#e8dcc0", "roof": "#23485a", "barn": "#b89a78", "wood": "#8a6240", "window": "#ffd36b",
             "sign": "#fff7e6", "sign-ink": "#00263a", "sign-muted": "#4f6670", "you-sign": "#004c66", "claude-sign": "#a94e30"},
}


def tokens(theme):
    return "\n".join(f"  --dg-{k}: {v};" for k, v in TOKENS[theme].items())


def page():
    figs = [("Le parcours", workflow()), ("Du ticket Jira au plan", jira())]
    sections = []
    for title, (pc, cap) in figs:
        pair = []
        for theme in ("light", "dark"):
            svg = pc.svg().replace(f'"dg-{pc.name}-', f'"dg-{pc.name}-{theme}-').replace(f'#dg-{pc.name}-', f'#dg-{pc.name}-{theme}-')
            pair.append(f'<div class="theme {theme}"><p class="tag">{"Jour (thème clair)" if theme == "light" else "Nuit (thème sombre)"}</p>'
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
figure.diagram > .scroll {{ overflow-x: auto; border-radius: 12px; }}
figure.diagram > .scroll:focus-visible {{ outline: 3px solid var(--dg-sky-you); outline-offset: 2px; }}
figure.diagram svg {{ display: block; width: 100%; height: auto; min-width: 560px; }}
figure.diagram figcaption {{ font-size: .92em; color: var(--dg-muted); }}
figure.diagram text {{ font-family: inherit; }}
figure.diagram .mono {{ font-family: "IBM Plex Mono", ui-monospace, Menlo, Consolas, monospace; }}
</style>
</head>
<body>
<main>
<header>
<h1>Schémas illustrés — maquette v5, paysages animés</h1>
<p>Une ambiance de film d'animation pastoral : collines en couches, gros nuages, chemin de campagne, arbres ronds. Le thème sombre est la même scène, la nuit. Claude est une petite créature terracotta avec son étincelle ; vous êtes en bleu nuit. Les étiquettes sont peintes sur des panneaux de bois, lisibles de jour comme de nuit. Deux scènes pour juger le style ; les autres suivront s'il te convient.</p>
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
