#!/usr/bin/env python3
"""Builds the mockup of the documentation's illustrated diagrams (index.html, next to this file).

Version 6: an office. Claude is a colleague at the next desk, someone you ask
to do something; Jira is a cloud seen through the window, outside the office.
The drawing style of version 5 is kept: flat soft shapes, round characters,
no gradient, blur or filter.

- Claude is terracotta (#D97757, Claude's own colour), with its spark and a
  badge; you wear navy blue.
- The light theme is the office by day; the dark theme is the same office in
  the evening, lamps on.
- Labels are written on sticky notes, so their contrast does not depend on
  the scene; text that carries meaning is upright, at 14 units or more.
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

    # The room.
    def room(self, floor_y):
        self.add(f'<rect width="{self.w}" height="{floor_y}" style="fill:var(--dg-wall)"/>'
                 f'<rect y="{floor_y}" width="{self.w}" height="{self.h-floor_y}" style="fill:var(--dg-floor)"/>'
                 f'<rect y="{floor_y-6}" width="{self.w}" height="8" style="fill:var(--dg-skirting)"/>')
        for i in range(0, self.w, 64):
            self.add(f'<path d="M{i},{floor_y+2} L{i-40},{self.h}" style="stroke:var(--dg-floor-line)" stroke-width="1.5"/>')

    def window(self, x, y, w, h, clouds=True):
        g = f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="4" style="fill:var(--dg-sky);{SK}" stroke-width="5"/>'
        g += f'<circle cx="{x+w-30}" cy="{y+28}" r="14" style="fill:var(--dg-sun)"/><circle cx="{x+w-24}" cy="{y+24}" r="12" style="fill:var(--dg-moon-cut)"/>'
        if clouds:
            g += self._cloud(x + 46, y + h - 30, 0.42, "cloud")
        for (sx, sy) in ((x + 20, y + 20), (x + w / 2, y + 14), (x + 30, y + 52)):
            g += f'<circle cx="{f(sx)}" cy="{f(sy)}" r="1.4" style="fill:var(--dg-star)"/>'
        g += f'<path d="M{x+w/2},{y} V{y+h} M{x},{y+h/2} H{x+w}" style="stroke:var(--dg-frame)" stroke-width="5"/>'
        g += f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="4" style="fill:none;{SK}" stroke-width="2.2"/>'
        g += f'<rect x="{x-8}" y="{y+h}" width="{w+16}" height="8" rx="2" style="fill:var(--dg-frame);{SK}" stroke-width="2"/>'
        self.add(g)

    def _cloud(self, x, y, s, tone, dashed=False):
        st = (f'fill:var(--dg-sky);stroke:var(--dg-sky-ink)" stroke-width="{2.2/s}" stroke-dasharray="{6/s} {6/s}" stroke-linejoin="round'
              if dashed else f'fill:var(--dg-{tone})')
        return (f'<g transform="translate({f(x)} {f(y)}) scale({s})"><path d="M-70,22 C-86,22 -88,0 -68,-2 C-70,-26 -40,-34 -28,-18 '
                f'C-20,-46 22,-48 28,-20 C40,-34 70,-28 66,-4 C86,-4 88,22 68,22 Z" style="{st}"/></g>')

    def plant(self, x, y, s=1.0):
        g = f'<g transform="translate({f(x)} {f(y)}) scale({s})">'
        for (a, l, t) in ((-40, 46, "leaf-dark"), (-12, 58, "leaf"), (16, 52, "leaf-dark"), (40, 42, "leaf")):
            r = math.radians(a - 90)
            ex, ey = l * math.cos(r), -28 + l * math.sin(r)
            g += f'<path d="M0,-28 Q{f(ex*0.2-8)},{f(-28+(ey+28)*0.6)} {f(ex)},{f(ey)} Q{f(ex*0.6+8)},{f(-28+(ey+28)*0.4)} 0,-28 Z" style="fill:var(--dg-{t});{SK}" stroke-width="1.8"/>'
        g += f'<path d="M-16,-30 H16 L12,0 H-12 Z" style="fill:var(--dg-pot);{SK}"/>'
        self.add(g + "</g>")

    def clock(self, x, y):
        self.add(f'<circle cx="{x}" cy="{y}" r="18" style="fill:var(--dg-paper);{SK}"/>'
                 f'<path d="M{x},{y} V{y-11} M{x},{y} L{x+8},{y+4}" style="{SK}"/>')

    def desk(self, x, y, w, panel=True):
        """A desk whose top is at y, from x to x + w."""
        g = f'<rect x="{x}" y="{y}" width="{w}" height="10" rx="3" style="fill:var(--dg-desk);{SK}"/>'
        if panel:
            g += f'<rect x="{x+8}" y="{y+10}" width="{w-16}" height="48" style="fill:var(--dg-desk-front);{SK}"/>'
            g += f'<rect x="{x+w-46}" y="{y+18}" width="30" height="16" rx="2" style="fill:var(--dg-desk);{SK}" stroke-width="1.6"/>'
        self.add(g)

    def chair_back(self, x, y):
        self.add(f'<rect x="{x-24}" y="{y-58}" width="48" height="56" rx="14" style="fill:var(--dg-chair);{SK}"/>')

    def laptop(self, x, y, facing=1, code=False):
        """A laptop on a desk top at y; its screen faces the viewer if code is True."""
        if code:
            g = (f'<rect x="{x-34}" y="{y-50}" width="68" height="46" rx="4" style="fill:var(--dg-screen);{SK}"/>'
                 f'<path d="M{x-40},{y-2} H{x+40}" style="{SK}" stroke-width="5"/>')
            for i, (dx, w) in enumerate(((0, 22), (8, 30), (8, 18), (0, 26))):
                g += f'<path d="M{x-26+dx},{y-40+i*9} h{w}" style="stroke:var(--dg-term)" stroke-width="2.6" stroke-linecap="round"/>'
            self.add(g)
            return
        self.add(f'<path d="M{x},{y-2} L{x+facing*10},{y-40} L{x+facing*18},{y-40} L{x+facing*8},{y-2} Z" style="fill:var(--dg-laptop);{SK}"/>'
                 f'<path d="M{x-facing*30},{y-1} H{x+facing*10}" style="{SK}" stroke-width="4"/>')

    def mug(self, x, y):
        self.add(f'<path d="M{x-7},{y-16} H{x+7} V{y-2} Q{x},{y+1} {x-7},{y-2} Z" style="fill:var(--dg-mug);{SK}" stroke-width="1.8"/>'
                 f'<path d="M{x+7},{y-12} q6,0 6,4 q0,4 -6,4" style="fill:none;{SK}" stroke-width="1.8"/>')

    # Characters.
    def person(self, x, y, s=1.0, arm=None, seated=False, look=0):
        """You, in navy: feet at (x, y) standing, or seated with the waist at (x, y)."""
        g = f'<g transform="translate({f(x)} {f(y)}) scale({s})">'
        if not seated:
            g += '<ellipse cx="2" cy="0" rx="16" ry="4" style="fill:var(--dg-shade)"/>'
            g += f'<path d="M-6,-1 V-14 M6,-1 V-14" style="fill:none;{SK}" stroke-width="5.5"/><path d="M-6,-1 V-14 M6,-1 V-14" style="fill:none;stroke:var(--dg-legs)" stroke-width="3"/>'
        g += f'<path d="M-15,-10 C-16,-34 -10,-44 0,-44 C10,-44 16,-34 15,-10 Z" style="fill:var(--dg-you);{SK}"/>'
        if arm == "up":
            g += f'<path d="M12,-34 Q22,-44 22,-56" style="fill:none;{SK}" stroke-width="6"/><path d="M12,-34 Q22,-44 22,-56" style="fill:none;stroke:var(--dg-you)" stroke-width="3.2"/>'
            g += f'<circle cx="22" cy="-58" r="4" style="fill:var(--dg-skin);{SK}" stroke-width="1.8"/>'
        if arm == "front":
            g += f'<path d="M12,-32 Q22,-28 27,-34" style="fill:none;{SK}" stroke-width="6"/><path d="M12,-32 Q22,-28 27,-34" style="fill:none;stroke:var(--dg-you)" stroke-width="3.2"/>'
            g += f'<circle cx="29" cy="-35" r="4" style="fill:var(--dg-skin);{SK}" stroke-width="1.8"/>'
        g += f'<circle cx="0" cy="-56" r="14" style="fill:var(--dg-skin);{SK}"/>'
        g += f'<path d="M-14,-58 C-15,-76 15,-76 14,-58 C9,-66 2,-63 -1,-68 C-4,-62 -9,-64 -14,-58 Z" style="fill:var(--dg-hair);{SK}"/>'
        g += f'<ellipse cx="{-7+look}" cy="-50" rx="3.2" ry="2" style="fill:var(--dg-cheek)"/><ellipse cx="{7+look}" cy="-50" rx="3.2" ry="2" style="fill:var(--dg-cheek)"/>'
        g += f'<circle cx="{-4.5+look}" cy="-55" r="1.8" style="fill:var(--dg-stroke)"/><circle cx="{4.5+look}" cy="-55" r="1.8" style="fill:var(--dg-stroke)"/>'
        g += f'<path d="M{-3+look},-49.5 Q{look},-47.5 {3+look},-49.5" style="fill:none;stroke:var(--dg-stroke)" stroke-width="1.5" stroke-linecap="round"/>'
        self.add(g + "</g>")

    def claude(self, x, y, s=1.0, look=0, hat=False):
        """Claude, the colleague: a round terracotta figure with a spark and a badge; its base at (x, y)."""
        g = f'<g transform="translate({f(x)} {f(y)}) scale({s})">'
        g += f'<path d="M-20,0 C-28,-26 -22,-54 0,-54 C22,-54 28,-26 20,0 Z" style="fill:var(--dg-claude);{SK}"/>'
        g += '<path d="M-11,-2 C-13,-16 -7,-24 0,-24 C7,-24 13,-16 11,-2 Z" style="fill:var(--dg-claude-belly)"/>'
        g += f'<ellipse cx="{-7+look}" cy="-37" rx="4.2" ry="5.2" style="fill:var(--dg-skin);{SK}" stroke-width="1.6"/><ellipse cx="{7+look}" cy="-37" rx="4.2" ry="5.2" style="fill:var(--dg-skin);{SK}" stroke-width="1.6"/>'
        g += f'<circle cx="{-6+look*1.3}" cy="-36" r="2.2" style="fill:var(--dg-stroke)"/><circle cx="{8+look*1.3}" cy="-36" r="2.2" style="fill:var(--dg-stroke)"/>'
        g += f'<ellipse cx="{-13+look}" cy="-29" rx="3" ry="1.8" style="fill:var(--dg-cheek)"/><ellipse cx="{13+look}" cy="-29" rx="3" ry="1.8" style="fill:var(--dg-cheek)"/>'
        g += f'<path d="M{-3+look},-29 Q{look},-27 {3+look},-29" style="fill:none;stroke:var(--dg-stroke)" stroke-width="1.5" stroke-linecap="round"/>'
        # The badge on its lanyard.
        g += f'<path d="M-9,-22 L0,-12 L9,-22" style="fill:none;stroke:var(--dg-lanyard)" stroke-width="2"/>'
        g += f'<rect x="-6" y="-13" width="12" height="9" rx="1.5" style="fill:var(--dg-paper);{SK}" stroke-width="1.4"/>'
        g += f'<path d="M0,-54 Q2,-62 0,-66" style="fill:none;{SK}" stroke-width="2"/>'
        sp = " ".join(f"{f(r*math.cos(a*math.pi/6))},{f(-74+r*math.sin(a*math.pi/6))}" for a, r in ((a, 10 if a % 2 == 0 else 4) for a in range(12)))
        g += f'<polygon points="{sp}" style="fill:var(--dg-spark);{SK}" stroke-width="1.6"/>'
        if hat:
            g += f'<path d="M-18,-46 C-18,-64 18,-64 18,-46 Z" style="fill:var(--dg-yellow);{SK}"/><path d="M-23,-46 H23" style="{SK}" stroke-width="3.5"/>'
        self.add(g + "</g>")

    # Things.
    def paper(self, x, y, w=30, h=38, rot=0, first=False):
        g = f'<g transform="rotate({rot} {f(x+w/2)} {f(y+h/2)})"><rect x="{f(x)}" y="{f(y)}" width="{w}" height="{h}" rx="2" style="fill:var(--dg-paper);{SK}" stroke-width="1.8"/>'
        for i in range(int((h - 10) / 7)):
            col = "claude" if first and i == 0 else "doc-line"
            g += f'<path d="M{f(x+5)},{f(y+8+i*7)} H{f(x+w-6-(i % 3)*4)}" style="stroke:var(--dg-{col})" stroke-width="{2.8 if first and i == 0 else 1.8}" stroke-linecap="round"/>'
        self.add(g + "</g>")

    def bubble(self, x, y, lines, tail):
        w = max(len(s) for s in lines) * 7.4 + 26
        h = len(lines) * 19 + 14
        tx, ty = tail
        bx = min(max(tx - 8, x + 16), x + w - 32)
        txt = "".join(f'<text x="{f(x+13)}" y="{f(y+24+i*19)}" font-size="14" font-weight="600" style="fill:var(--dg-note-ink)">{s}</text>'
                      for i, s in enumerate(lines))
        self.add(f'<path d="M{f(x+16)},{f(y)} H{f(x+w-16)} Q{f(x+w)},{f(y)} {f(x+w)},{f(y+16)} V{f(y+h-16)} Q{f(x+w)},{f(y+h)} {f(x+w-16)},{f(y+h)} '
                 f'H{f(bx+16)} L{f(tx)},{f(ty)} L{f(bx)},{f(y+h)} H{f(x+16)} Q{f(x)},{f(y+h)} {f(x)},{f(y+h-16)} V{f(y+16)} Q{f(x)},{f(y)} {f(x+16)},{f(y)} Z" '
                 f'style="fill:var(--dg-paper);{SK}"/>{txt}')

    def note(self, x, y, n, who, name, sub, w=136, rot=0):
        """A sticky note; its top-left at (x, y)."""
        fill = {"you": "you", "claude": "claude"}.get(who, "reader")
        ink = {"you": "on-you", "claude": "on-claude"}.get(who, "note-ink")
        wc = {"you": "you-note", "claude": "claude-note"}.get(who)
        wl = {"you": "vous", "claude": "Claude"}.get(who)
        g = f'<g transform="rotate({rot} {f(x+w/2)} {f(y+30)})">'
        g += f'<rect x="{f(x+3)}" y="{f(y+4)}" width="{w}" height="58" rx="2" style="fill:var(--dg-shade)"/>'
        g += f'<rect x="{f(x)}" y="{f(y)}" width="{w}" height="58" rx="2" style="fill:var(--dg-note);{SK}" stroke-width="1.8"/>'
        g += f'<rect x="{f(x+w/2-16)}" y="{f(y-6)}" width="32" height="12" rx="1" style="fill:var(--dg-tape)"/>'
        g += f'<circle cx="{f(x+18)}" cy="{f(y+21)}" r="11" style="fill:var(--dg-{fill});{SK}" stroke-width="1.8"/>'
        g += f'<text x="{f(x+18)}" y="{f(y+25.5)}" text-anchor="middle" font-size="13" font-weight="700" style="fill:var(--dg-{ink})">{n}</text>'
        g += f'<text x="{f(x+36)}" y="{f(y+26)}" font-size="15" font-weight="700" style="fill:var(--dg-note-ink)">{name}</text>'
        g += (f'<text x="{f(x+10)}" y="{f(y+47)}" font-size="14" style="fill:var(--dg-note-muted)">'
              + (f'<tspan font-weight="700" style="fill:var(--dg-{wc})">{wl}</tspan> · ' if wl else "") + f'{sub}</text>')
        self.add(g + "</g>")

    def arrow(self, d, tone, label=None, at=None, dashed=True):
        da = ' stroke-dasharray="2 7"' if dashed else ""
        self.add(f'<path d="{d}" style="fill:none;stroke:var(--dg-{tone})" stroke-width="3.2" stroke-linecap="round"{da} '
                 f'marker-end="url(#dg-{self.name}-tip-{tone})"/>')
        if label:
            self.add(f'<text x="{f(at[0])}" y="{f(at[1])}" text-anchor="middle" font-size="14" font-weight="700" style="fill:var(--dg-{tone})">{label}</text>')

    def wall_text(self, x, y, s, anchor="middle"):
        self.add(f'<text x="{f(x)}" y="{f(y)}" text-anchor="{anchor}" font-size="14" font-weight="700" style="fill:var(--dg-wall-ink)">{s}</text>')

    def svg(self):
        n = self.name
        tips = "".join(f'<marker id="dg-{n}-tip-{t}" viewBox="0 0 10 10" refX="6" refY="5" markerWidth="5" markerHeight="5" '
                       f'orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" style="fill:var(--dg-{t})"/></marker>'
                       for t in ("wall-you", "wall-claude"))
        return (f'<svg class="drawn" viewBox="0 0 {self.w} {self.h}" role="img" aria-label="{self.aria}">\n'
                f'<defs>{tips}</defs>\n' + "\n".join(self.parts) + "\n</svg>")


# 1. The journey of a change, across the office.
def workflow():
    p = Pic("workflow", 760, 470,
            "Le parcours d'une modification, dans un bureau, en cinq étapes : 1, à votre bureau, vous demandez à Claude, votre collègue, « Tu peux ajouter un mode sombre ? » ; 2, à son bureau, Claude rédige le plan ; 3, au tableau, vous approuvez le plan d'un tampon, ou vous demandez des corrections qui le renvoient à Claude : rien ne se fait sans votre accord ; 4, Claude réalise, tâche par tâche, chaque tâche testée ; 5, le plan est classé dans l'armoire, avec le code.")
    fy = 340
    p.room(fy)
    p.window(590, 34, 150, 110)
    p.clock(546, 64)
    # 1. You, at your desk, turned to Claude.
    p.chair_back(78, 276)
    p.person(78, 282, 1.0, "up", seated=True, look=2)
    p.desk(20, 278, 120)
    p.mug(42, 278)
    p.bubble(20, 120, ["« Tu peux ajouter", "un mode sombre ? »"], (90, 206))
    # 2. Claude, at the next desk, writes the plan.
    p.chair_back(236, 276)
    p.claude(236, 286, 1.0, look=-2)
    p.desk(172, 278, 128)
    p.laptop(270, 278, -1)
    for k, (dx, r) in enumerate(((0, -8), (10, 4), (20, -3), (30, 9))):
        p.paper(170 + dx, 250 - k * 2, 20, 26, r)
    # 3. The whiteboard: you approve, or send it back.
    p.add(f'<rect x="352" y="112" width="140" height="104" rx="4" style="fill:var(--dg-board);{SK}" stroke-width="3"/>'
          f'<path d="M380,216 L372,{fy} M464,216 L472,{fy}" style="{SK}" stroke-width="3"/>')
    p.paper(372, 124, 44, 56)
    p.paper(424, 130, 44, 56, 4)
    p.add('<g transform="rotate(-14 420 190)"><rect x="396" y="176" width="50" height="26" rx="4" style="fill:var(--dg-board);stroke:var(--dg-ok)" stroke-width="3"/>'
          '<text x="421" y="195" text-anchor="middle" font-size="16" font-weight="700" style="fill:var(--dg-ok)">OK</text></g>')
    p.person(334, fy, 1.05, "front", look=2)
    p.arrow("M350,146 C326,112 276,124 256,192", "wall-you")
    p.add('<text x="322" y="110" text-anchor="end" font-size="14" font-weight="700" style="fill:var(--dg-wall-you)">corrections</text>')
    p.wall_text(422, 76, "rien ne se fait")
    p.wall_text(422, 94, "sans votre accord")
    # 4. Claude, at its desk, builds and tests.
    p.chair_back(560, 276)
    p.claude(560, 286, 1.0, look=2, hat=True)
    p.desk(520, 278, 150)
    p.laptop(628, 278, code=True)
    p.add(f'<circle cx="662" cy="222" r="11" style="fill:var(--dg-green);{SK}"/><path d="M656,222 l4,4 l8,-8" style="fill:none;stroke:var(--dg-note-ink)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>')
    # 5. The filing cabinet.
    p.add(f'<rect x="684" y="196" width="64" height="{fy-196}" rx="3" style="fill:var(--dg-cabinet);{SK}"/>'
          + "".join(f'<rect x="692" y="{206+i*46}" width="48" height="38" rx="2" style="fill:var(--dg-cabinet-front);{SK}" stroke-width="1.8"/>'
                    f'<path d="M708,{222+i*46} h16" style="{SK}" stroke-width="3"/>' for i in range(3)))
    p.paper(700, 172, 30, 36, -6)
    for x, n, who, name, sub, r in ((14, 1, "you", "Demander", "à Claude", -2), (164, 2, "claude", "Planifier", "le plan", 1.5),
                                    (314, 3, "you", "Approuver", "ou corriger", -1), (464, 4, "claude", "Réaliser", "et tester", 2),
                                    (614, 5, None, "Archiver", "avec le code", -1.5)):
        p.note(x, 384, n, who, name, sub, 134, r)
    cap = ("Le parcours d'une modification, comme au bureau : vous demandez à Claude, votre collègue, puis vous validez son plan ; "
           "en bleu nuit, ce que vous faites, en terracotta, ce que fait Claude. Rien ne se fait sans votre accord.")
    return p, cap


# 2. From a Jira ticket to a plan.
def jira():
    p = Pic("jira", 760, 450,
            "D'un ticket Jira à un plan, au bureau : vous demandez à Claude, votre collègue, « Tu peux préparer un plan pour PROJ-123 ? » ; Claude lit le ticket PROJ-123 dans Jira, un nuage dehors, hors de Compagnon, une seule fois et sans le modifier ; Claude vous rend proposal.md, dont la première ligne cite le ticket.")
    fy = 330
    p.room(fy)
    p.window(392, 26, 220, 140, clouds=False)
    p.add(p._cloud(470, 96, 0.62, "cloud", dashed=True))
    p.add('<text x="470" y="104" text-anchor="middle" font-size="16" font-weight="700" style="fill:var(--dg-sky-ink)">Jira</text>')
    p.add(f'<g transform="rotate(-6 566 120)"><rect x="530" y="104" width="76" height="28" rx="3" style="fill:var(--dg-yellow);{SK}"/>'
          '<text x="538" y="123" font-size="12" font-weight="700" class="mono" style="fill:var(--dg-note-ink)">PROJ-123</text></g>')
    p.plant(720, fy, 1.0)
    # You and Claude, side by side.
    p.chair_back(110, 266)
    p.person(110, 272, 1.0, "up", seated=True, look=2)
    p.desk(40, 268, 150)
    p.mug(64, 268)
    p.bubble(14, 116, ["« Tu peux préparer un plan", "pour PROJ-123 ? »"], (118, 196))
    p.chair_back(290, 266)
    p.claude(290, 276, 1.05, look=2)
    p.desk(236, 268, 150)
    p.laptop(360, 268, code=True)
    # Claude reads Jira once, and never writes to it.
    p.arrow("M466,128 C446,160 420,176 396,194", "wall-claude")
    p.wall_text(384, 146, "lu une fois,", "end")
    p.wall_text(384, 164, "jamais modifié", "end")
    # The plan, handed back.
    p.add(f'<rect x="560" y="196" width="128" height="10" rx="3" style="fill:var(--dg-desk);{SK}"/><path d="M572,206 V{fy} M676,206 V{fy}" style="{SK}" stroke-width="4"/>')
    p.paper(582, 150, 74, 92, -4, first=True)
    p.arrow("M392,230 C450,236 520,222 566,206", "wall-claude", "Claude vous rend le plan", (520, 266))
    p.add('<text x="624" y="300" text-anchor="middle" font-size="15" font-weight="700" class="mono" style="fill:var(--dg-wall-ink)">proposal.md</text>')
    for x, n, who, name, sub, r in ((40, 1, "you", "Demander", "PROJ-123", -2), (284, 2, "claude", "Lire Jira", "une fois", 1.5),
                                    (528, 3, "claude", "Écrire", "proposal.md", -1)):
        p.note(x, 368, n, who, name, sub, 176, r)
    cap = ("D'un ticket Jira à un plan, comme au bureau : vous demandez à Claude, votre collègue ; il lit le ticket dans Jira, le nuage dehors "
           "(en pointillés : hors de Compagnon), une fois et sans le modifier, puis vous rend le plan, qui cite le ticket dès sa première ligne.")
    return p, cap


TOKENS = {
    "light": {"bg": "#ffffff", "ink": "#00263a", "muted": "#4f6670", "stroke": "#00263a",
              "wall": "#f4efe4", "wall-ink": "#00263a", "wall-you": "#004c66", "wall-claude": "#a94e30",
              "floor": "#e2d2b6", "floor-line": "#d3c09f", "skirting": "#d8c7a6",
              "sky": "#cfeaf5", "sky-ink": "#00263a", "sun": "#ffd36b", "moon-cut": "transparent", "star": "#cfeaf5",
              "cloud": "#ffffff", "frame": "#ffffff",
              "desk": "#e9c9a3", "desk-front": "#d9b48a", "chair": "#4b6b7a", "laptop": "#a7b8bf",
              "screen": "#00263a", "term": "#3fd9b6", "mug": "#ffffff", "board": "#ffffff",
              "cabinet": "#c9d6db", "cabinet-front": "#e3eaed", "leaf": "#4fa77f", "leaf-dark": "#3a8a66", "pot": "#ff8a70",
              "you": "#004c66", "on-you": "#ffffff", "reader": "#c9d6db", "legs": "#00394d",
              "claude": "#d97757", "claude-belly": "#eaa486", "on-claude": "#00263a", "spark": "#ffc94d", "lanyard": "#004c66",
              "skin": "#fff7ee", "hair": "#3b2a22", "cheek": "#f6b6a4", "shade": "#d8c7a6",
              "paper": "#ffffff", "doc-line": "#a7b8bf", "ok": "#004c66", "yellow": "#ffc94d", "green": "#3fd9b6",
              "note": "#ffe28a", "tape": "#f4efe4", "note-ink": "#00263a", "note-muted": "#4a5a52",
              "you-note": "#004c66", "claude-note": "#9a4528"},
    "dark": {"bg": "#00394d", "ink": "#f2f7f8", "muted": "#b4c8cf", "stroke": "#00263a",
             "wall": "#1c4a5a", "wall-ink": "#f2f7f8", "wall-you": "#7cc8e2", "wall-claude": "#f0b49a",
             "floor": "#3b4f55", "floor-line": "#33474d", "skirting": "#2e4248",
             "sky": "#00263a", "sky-ink": "#f2f7f8", "sun": "#f4f1d0", "moon-cut": "#00263a", "star": "#f2f7f8",
             "cloud": "#1a5568", "frame": "#c9d6db",
             "desk": "#b89a78", "desk-front": "#9c7f60", "chair": "#00263a", "laptop": "#7d8f96",
             "screen": "#00263a", "term": "#3fd9b6", "mug": "#ffffff", "board": "#e8eef1",
             "cabinet": "#7d8f96", "cabinet-front": "#a7b8bf", "leaf": "#2f9673", "leaf-dark": "#21785b", "pot": "#ff8a70",
             "you": "#7cc8e2", "on-you": "#00263a", "reader": "#c9d6db", "legs": "#00263a",
             "claude": "#d97757", "claude-belly": "#eaa486", "on-claude": "#00263a", "spark": "#ffc94d", "lanyard": "#7cc8e2",
             "skin": "#fff7ee", "hair": "#3b2a22", "cheek": "#f6b6a4", "shade": "#2e4248",
             "paper": "#ffffff", "doc-line": "#a7b8bf", "ok": "#004c66", "yellow": "#ffc94d", "green": "#3fd9b6",
             "note": "#ffe28a", "tape": "#c9d6db", "note-ink": "#00263a", "note-muted": "#4a5a52",
             "you-note": "#004c66", "claude-note": "#9a4528"},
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
            pair.append(f'<div class="theme {theme}"><p class="tag">{"Journée (thème clair)" if theme == "light" else "Soirée (thème sombre)"}</p>'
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
figure.diagram > .scroll:focus-visible {{ outline: 3px solid var(--dg-wall-you); outline-offset: 2px; }}
figure.diagram svg {{ display: block; width: 100%; height: auto; min-width: 560px; }}
figure.diagram figcaption {{ font-size: .92em; color: var(--dg-muted); }}
figure.diagram text {{ font-family: inherit; }}
figure.diagram .mono {{ font-family: "IBM Plex Mono", ui-monospace, Menlo, Consolas, monospace; }}
</style>
</head>
<body>
<main>
<header>
<h1>Schémas illustrés — maquette v6, au bureau</h1>
<p>Claude est un collègue, au bureau d'à côté, avec son badge : on lui demande quelque chose, il prépare, vous validez. Jira est un nuage qu'on voit par la fenêtre, hors du bureau, donc hors de Compagnon. Le thème sombre est le même bureau en soirée. Les étapes sont écrites sur des post-it. Deux scènes pour juger le thème ; les autres suivront s'il te convient.</p>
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
