#!/usr/bin/env python3
"""Builds the mockup of the isometric diagrams (index.html, next to this file).

Version 3: one scene per diagram, like a small model — figures, objects, rails
and stations — after the owner asked for diagrams "more visual and modern".
The rules of version 2 still hold: coral is you, navy is Claude, everything
else is neutral; dashed means outside the product; text that carries meaning
is upright, at 14 units or more; every link has a direction and a verb.

The output is plain SVG, as the chapters will hold it: each face is a <rect>
or <path> in a <g> carrying one of three fixed isometric matrices. This
script only does the projection arithmetic once.
"""

from pathlib import Path

C, S = 0.866, 0.5


def f(x):
    return f"{x:.1f}".rstrip("0").rstrip(".")


ON = {"coral": "on-accent", "navy": "on-navy"}
OUT = 'stroke:var(--dg-outline)" stroke-width="1.5" stroke-linejoin="round'


class Scene:
    def __init__(self, name, w, h, family, aria, ox, oy):
        self.name, self.w, self.h, self.family, self.aria = name, w, h, family, aria
        self.ox, self.oy = ox, oy
        self.parts = []

    # Projection: world (u, v, z) to screen, and a screen ground point back to world.
    def W(self, u, v, z=0):
        return (self.ox + C * (u - v), self.oy + S * (u + v) - z)

    def G(self, x, y):
        a, b = (x - self.ox) / C, 2 * (y - self.oy)
        return ((a + b) / 2, (b - a) / 2)

    def add(self, s):
        self.parts.append(s)

    # Faces.
    def face_t(self, u, v, z, w, d, fill, extra="", dash=""):
        x, y = self.W(u, v, z)
        return (f'<g transform="matrix(0.866 0.5 -0.866 0.5 {f(x)} {f(y)})"><rect width="{f(w)}" height="{f(d)}" '
                f'style="fill:var(--dg-{fill});{OUT}"{dash}/>{extra}</g>')

    def face_l(self, u, v, z, w, h, fill, extra="", dash=""):
        x, y = self.W(u, v, z + h)
        return (f'<g transform="matrix(0.866 0.5 0 1 {f(x)} {f(y)})"><rect width="{f(w)}" height="{f(h)}" '
                f'style="fill:var(--dg-{fill});{OUT}"{dash}/>{extra}</g>')

    def face_r(self, u, v, z, d, h, fill, extra="", dash=""):
        x, y = self.W(u, v + d, z + h)
        return (f'<g transform="matrix(0.866 -0.5 0 1 {f(x)} {f(y)})"><rect width="{f(d)}" height="{f(h)}" '
                f'style="fill:var(--dg-{fill});{OUT}"{dash}/>{extra}</g>')

    def shadow(self, u, v, w, d, k):
        ps = [self.W(u + k * .25, v + k, 0), self.W(u + w + k * .25, v + k, 0),
              self.W(u + w + k * .25, v + d + k, 0), self.W(u + k * .25, v + d + k, 0)]
        self.add(f'<polygon points="{" ".join(f"{f(x)},{f(y)}" for x, y in ps)}" style="fill:var(--dg-shadow)"/>')

    def box(self, u, v, z, w, d, h, top="top", left="front", right="side", tag=None, tag_size=14,
            dashed=False, shadow=True, top_extra="", right_extra=""):
        if shadow and z == 0:
            self.shadow(u, v, w, d, h * .55 + 6)
        dash = ' stroke-dasharray="6 4"' if dashed else ""
        if tag:
            right_extra += (f'<text x="8" y="{f(h/2+tag_size*.36)}" class="cap" font-size="{tag_size}" '
                            f'style="fill:var(--dg-{ON.get(right, "ink")})">{tag}</text>')
        self.add("<g>" + self.face_t(u, v, z + h, w, d, top, top_extra, dash)
                 + self.face_l(u, v + d, z, w, h, left, "", dash)
                 + self.face_r(u + w, v, z, d, h, right, right_extra, dash) + "</g>")

    # Objects.
    def pad(self, x, y, size, actor):
        """A floor tile centred on the screen point (x, y), its rising edge in the actor's colour."""
        u, v = self.G(x, y)
        self.box(u - size / 2, v - size / 2, 0, size, size, 10, right=actor)

    def person(self, x, y, actor):
        """A figure standing on the screen point (x, y). Coral is you, navy is Claude, neutral is anyone."""
        fill = {"you": "coral", "claude": "navy"}.get(actor, "side")
        s = (f'<ellipse cx="{f(x+3)}" cy="{f(y)}" rx="13" ry="6" style="fill:var(--dg-shadow)"/>'
             f'<rect x="{f(x-11)}" y="{f(y-36)}" width="22" height="36" rx="10" style="fill:var(--dg-{fill});{OUT}"/>')
        if actor == "claude":
            s += (f'<rect x="{f(x-10)}" y="{f(y-58)}" width="20" height="20" rx="6" style="fill:var(--dg-navy);{OUT}"/>'
                  f'<path d="M{f(x)},{f(y-54)} L{f(x+2.2)},{f(y-50.2)} L{f(x+6)},{f(y-48)} L{f(x+2.2)},{f(y-45.8)} '
                  f'L{f(x)},{f(y-42)} L{f(x-2.2)},{f(y-45.8)} L{f(x-6)},{f(y-48)} L{f(x-2.2)},{f(y-50.2)} z" '
                  f'style="fill:var(--dg-on-navy)"/>')
        else:
            s += f'<circle cx="{f(x)}" cy="{f(y-47)}" r="10" style="fill:var(--dg-top);{OUT}"/>'
        self.add(f"<g>{s}</g>")

    def bubble(self, x, y, lines, tail, mono=False):
        """A speech bubble whose top-left corner is (x, y), its tail pointing at `tail`."""
        w = max(len(s) for s in lines) * (8.4 if mono else 7.4) + 26
        h = len(lines) * 20 + 14
        tx, ty = tail
        bx = min(max(tx, x + 18), x + w - 30)
        cls = ' class="mono"' if mono else ""
        txt = "".join(f'<text x="{f(x+13)}" y="{f(y+24+i*20)}" font-size="14"{cls} style="fill:var(--dg-ink)">{s}</text>'
                      for i, s in enumerate(lines))
        self.add(f'<g><path d="M{f(x+10)},{f(y)} H{f(x+w-10)} Q{f(x+w)},{f(y)} {f(x+w)},{f(y+10)} V{f(y+h-10)} '
                 f'Q{f(x+w)},{f(y+h)} {f(x+w-10)},{f(y+h)} H{f(bx+12)} L{f(tx)},{f(ty)} L{f(bx)},{f(y+h)} H{f(x+10)} '
                 f'Q{f(x)},{f(y+h)} {f(x)},{f(y+h-10)} V{f(y+10)} Q{f(x)},{f(y)} {f(x+10)},{f(y)} z" '
                 f'style="fill:var(--dg-top);{OUT}"/>{txt}</g>')

    def sheet(self, u, v, z, w=34, d=46, lines=3, first="line"):
        """A sheet of paper lying flat, with its lines of text."""
        ex = "".join(f'<line x1="6" y1="{f(8+i*9)}" x2="{f(w-6-(i == lines-1)*10)}" y2="{f(8+i*9)}" '
                     f'style="stroke:var(--dg-{first if i == 0 else "line"})" stroke-width="{2.5 if i == 0 else 1.5}" stroke-linecap="round"/>'
                     for i in range(lines))
        self.box(u, v, z, w, d, 3, top_extra=ex, shadow=False)

    def laptop(self, u, v):
        """An open laptop: its base on the floor, its screen facing the viewer, a terminal on it."""
        self.box(u, v, 0, 30, 44, 3)
        term = ("".join(f'<line x1="6" y1="{f(9+i*7)}" x2="{f(8+(18,30,12,24)[i])}" y2="{f(9+i*7)}" '
                        f'style="stroke:var(--dg-term)" stroke-width="2" stroke-linecap="round"/>' for i in range(4)))
        self.add(self.face_r(u, v, 3, 44, 34, "screen", term))

    def cubes(self, u, v):
        """Blocks being built, one by one."""
        for (du, dv, dz) in ((0, 0, 0), (0, 22, 0), (22, 0, 0), (0, 0, 20)):
            self.box(u + du, v + dv, dz, 20, 20, 20, shadow=dz == 0 and du == 0 and dv == 0)

    def check(self, x, y):
        self.add(f'<g><circle cx="{f(x)}" cy="{f(y)}" r="11" style="fill:var(--dg-navy);{OUT}"/>'
                 f'<path d="M{f(x-5)},{f(y)} L{f(x-1.5)},{f(y+4)} L{f(x+5.5)},{f(y-4)}" style="stroke:var(--dg-on-navy);fill:none" '
                 f'stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/></g>')

    def stamp(self, u, v, z):
        """A rubber stamp: its pad and its handle."""
        self.box(u, v, z, 18, 18, 7, top="coral", left="coral", right="coral")
        self.box(u + 6, v + 6, z + 7, 6, 6, 14)
        self.box(u + 3, v + 3, z + 21, 12, 12, 6, top="coral", left="coral", right="coral")

    def gate(self, u, v):
        """A barrier across the rail: two posts and a striped bar."""
        self.box(u, v, 0, 6, 6, 34, shadow=False)
        stripes = "".join(f'<rect x="{6+i*16}" y="0" width="8" height="6" style="fill:var(--dg-outline)"/>' for i in range(4))
        self.add(self.face_l(u + 6, v + 3, 26, 64, 6, "top", stripes))
        self.box(u + 70, v, 0, 6, 6, 34, shadow=False)

    def archive(self, u, v):
        """An archive box with its lid and a label."""
        self.box(u, v, 0, 46, 60, 34, tag=None)
        self.box(u - 3, v - 3, 34, 52, 66, 8)
        self.add(self.face_r(u + 46, v + 18, 10, 24, 14, "top", '<line x1="4" y1="7" x2="20" y2="7" style="stroke:var(--dg-line)" stroke-width="2"/>'))

    def rail(self, pts, actor="line", dashed=False, arrow=True, width=3):
        tok = {"you": "you", "claude": "claude"}.get(actor, "line")
        d = "M" + " L".join(f"{f(x)},{f(y)}" for x, y in pts)
        da = ' stroke-dasharray="7 6"' if dashed else ""
        m = f' marker-end="url(#dg-{self.name}-arrow-{tok})"' if arrow else ""
        self.add(f'<path d="{d}" style="stroke:var(--dg-{tok});fill:none" stroke-width="{width}" '
                 f'stroke-linecap="round" stroke-linejoin="round"{da}{m}/>')

    def dot(self, x, y, actor, full=True):
        tok = {"you": "you", "claude": "claude"}.get(actor, "line")
        if full:
            self.add(f'<circle cx="{f(x)}" cy="{f(y)}" r="5" style="fill:var(--dg-{tok})"/>')
        else:
            self.add(f'<circle cx="{f(x)}" cy="{f(y)}" r="7" style="fill:var(--dg-bg);stroke:var(--dg-{tok})" stroke-width="3"/>')

    def text(self, x, y, s, size=14, color="muted", weight=None, anchor="start", mono=False, cap=False):
        w = f' font-weight="{weight}"' if weight else ""
        cls = " ".join(c for c, on in (("mono", mono), ("cap", cap)) if on)
        cls = f' class="{cls}"' if cls else ""
        self.add(f'<text x="{f(x)}" y="{f(y)}" text-anchor="{anchor}" font-size="{size}"{w}{cls} '
                 f'style="fill:var(--dg-{color})">{s}</text>')

    def station(self, x, y, n, actor, name, subs, anchor="middle"):
        """An upright station label: a numbered disc in the actor's colour, the actor, the name, a line."""
        fill = {"you": "coral", "claude": "navy"}.get(actor, "side")
        num = ON.get(fill, "ink")
        who = {"you": ("Vous", "you-text"), "claude": ("Claude", "claude")}.get(actor, ("", "muted"))
        dx = {"middle": 0, "start": 0, "end": 0}[anchor]
        tx = x + (14 if anchor == "start" else 0)
        if anchor == "middle":
            self.add(f'<circle cx="{f(x)}" cy="{f(y)}" r="13" style="fill:var(--dg-{fill});{OUT}"/>'
                     f'<text x="{f(x)}" y="{f(y+5)}" text-anchor="middle" font-size="14" font-weight="700" style="fill:var(--dg-{num})">{n}</text>')
            y += 34
        if who[0]:
            self.text(x + dx, y, who[0], 12, who[1], 700, anchor, cap=True)
            y += 19
        self.text(x + dx, y, name, 16, "ink", 600, anchor)
        for i, s in enumerate(subs):
            self.text(x + dx, y + 19 + i * 18, s, 14, "muted", None, anchor)

    def svg(self):
        n = self.name
        markers = "".join(
            f'<marker id="dg-{n}-arrow-{t}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5" markerHeight="5" '
            f'orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" style="fill:var(--dg-{t})"/></marker>'
            for t in ("you", "claude", "line"))
        defs = (f'<defs><pattern id="dg-{n}-grid" width="69.28" height="40" patternUnits="userSpaceOnUse">'
                '<path d="M0,0 L69.28,40 M69.28,0 L0,40" style="stroke:var(--dg-grid)" stroke-width="0.75" fill="none"/>'
                f'</pattern>{markers}</defs><rect width="{self.w}" height="{self.h}" fill="url(#dg-{n}-grid)"/>')
        return (f'<svg class="iso {self.family}" viewBox="0 0 {self.w} {self.h}" role="img" aria-label="{self.aria}">\n'
                + defs + "\n" + "\n".join(self.parts) + "\n</svg>")


# 1. The workflow: five stations along one rail, a barrier after approval.
def workflow():
    sc = Scene("workflow", 760, 470, "tiles",
               "Le parcours d'une modification, en cinq étapes le long d'un rail : 1, vous demandez avec vos mots, par exemple « Ajoute un mode sombre » ; 2, Claude rédige le plan, quatre fichiers ; 3, vous l'approuvez d'un tampon, ou vous demandez des corrections qui le renvoient à Claude ; une barrière : rien ne passe sans votre accord ; 4, Claude le réalise, bloc par bloc, chaque tâche testée ; 5, la modification est archivée et le plan reste avec le code.",
               380, 40)
    s1, s2, s3, s4, s5 = (92, 318), (242, 231), (392, 318), (542, 231), (676, 309)
    sc.rail([(20, 360), s1, s2, s3, s4, s5], "line", arrow=False, width=3)
    for p in (s1, s3):
        sc.pad(*p, 92, "coral")
    for p in (s2, s4):
        sc.pad(*p, 92, "navy")
    sc.pad(*s5, 92, "side")
    # 1. You ask.
    sc.person(s1[0] - 4, s1[1] - 4, "you")
    sc.bubble(26, 188, ["« Ajoute un", "mode sombre »"], (s1[0] - 2, s1[1] - 62))
    # 2. Claude plans: a laptop and the four sheets.
    u, v = sc.G(*s2)
    sc.laptop(u - 34, v - 16)
    sc.person(s2[0] + 8, s2[1] + 14, "claude")
    for k in range(4):
        sc.sheet(u + 4, v - 30, 4 * k, 32, 40, 3, "line")
    # 3. You approve: a sheet and a stamp. Corrections go back.
    u, v = sc.G(*s3)
    sc.sheet(u - 20, v - 6, 10, 36, 48, 3, "line")
    sc.stamp(u + 2, v - 26, 10)
    sc.person(s3[0] + 24, s3[1] + 8, "you")
    sc.add(f'<path d="M{s3[0]-18},{s3[1]-70} C{s3[0]-50},{s3[1]-140} {s2[0]+50},{s2[1]-90} {s2[0]+22},{s2[1]-70}" '
           f'style="stroke:var(--dg-you);fill:none" stroke-width="2.5" marker-end="url(#dg-workflow-arrow-you)"/>')
    sc.text(330, 136, "corrections", 14, "you-text", 600, "middle")
    # The barrier: nothing passes without your approval.
    gu, gv = sc.G(468, 300)
    sc.gate(gu - 10, gv - 40)
    sc.text(478, 330, "rien ne passe", 14, "ink", 600)
    sc.text(478, 348, "sans votre accord", 14, "ink", 600)
    # 4. Claude builds, block by block, each one checked.
    u, v = sc.G(*s4)
    sc.cubes(u - 22, v - 22)
    sc.person(s4[0] + 30, s4[1] + 12, "claude")
    sc.check(s4[0] - 30, s4[1] - 62)
    # 5. Filed away.
    u, v = sc.G(*s5)
    sc.archive(u - 20, v - 28)
    # Labels: high stations above, low stations below.
    sc.station(s1[0], 374, 1, "you", "Demander", ["avec vos mots"])
    sc.station(s2[0], 40, 2, "claude", "Planifier", ["quatre fichiers"])
    sc.station(s3[0], 374, 3, "you", "Approuver", ["ou corriger"])
    sc.station(s4[0], 40, 4, "claude", "Réaliser", ["tâche par tâche, testé"])
    sc.station(s5[0], 374, 5, None, "Archiver", ["le plan reste"])
    cap = ("Le parcours d'une modification : les étapes en corail sont les vôtres, celles en bleu sont celles de Claude. "
           "La barrière après l'étape 3 : rien n'est réalisé avant votre accord.")
    return sc, cap


# 2. From a Jira ticket to a plan.
def jira():
    sc = Scene("jira", 760, 420, "rails",
               "D'un ticket Jira à un plan : vous dites à Claude « Prépare un plan pour PROJ-123 » ; Claude lit le ticket PROJ-123 dans Jira, hors de Compagnon, une seule fois et sans le modifier ; Claude écrit proposal.md, dont la première ligne cite le ticket.",
               380, 30)
    you, cl, doc = (120, 330), (360, 250), (610, 300)
    jira_at = (258, 146)
    # Jira: a building outside the product, dashed.
    u, v = sc.G(*jira_at)
    sc.box(u - 40, v - 40, 0, 80, 80, 70, dashed=True,
           right_extra="".join(f'<rect x="{12+i*22}" y="12" width="12" height="16" style="fill:var(--dg-side);{OUT}"/>' for i in range(3))
           + '<text x="10" y="56" class="cap" font-size="15" style="fill:var(--dg-ink)">Jira</text>')
    sc.text(24, 36, "Ticket PROJ-123", 16, "ink", 600)
    sc.text(24, 55, "Mode sombre pour", 14)
    sc.text(24, 73, "le tableau de bord", 14)
    sc.text(24, 91, "En cours", 14)
    # You.
    sc.pad(*you, 84, "coral")
    sc.person(you[0], you[1] - 2, "you")
    sc.bubble(40, 196, ["« Prépare un plan", "pour PROJ-123 »"], (you[0] - 4, you[1] - 60))
    # Claude, reading.
    sc.pad(*cl, 84, "navy")
    u, v = sc.G(*cl)
    sc.laptop(u - 30, v - 14)
    sc.person(cl[0] + 10, cl[1] + 14, "claude")
    # Links.
    sc.rail([(you[0] + 40, you[1] - 22), (cl[0] - 44, cl[1] + 20)], "you", width=3)
    sc.text(212, 318, "vous demandez", 14, "you-text", 600)
    sc.rail([(jira_at[0] + 40, jira_at[1] + 34), (cl[0] - 14, cl[1] - 52)], "claude", dashed=True, width=2.5)
    sc.text(372, 164, "lu une fois,", 14, "muted")
    sc.text(372, 182, "jamais modifié", 14, "muted")
    sc.rail([(cl[0] + 50, cl[1] + 4), (doc[0] - 96, doc[1] - 34)], "claude", width=3)
    sc.text(452, 232, "Claude écrit", 14, "claude", 600, "middle")
    # proposal.md, large, its first line written out on it.
    u, v = sc.G(*doc)
    first = ('<text x="8" y="16" font-size="11" class="mono" style="fill:var(--dg-ink)">Source : ticket PROJ-123</text>'
             + "".join(f'<line x1="8" y1="{f(30+i*12)}" x2="{f(130-i*18)}" y2="{f(30+i*12)}" style="stroke:var(--dg-line)" stroke-width="1.5" stroke-linecap="round"/>' for i in range(4)))
    sc.box(u - 70, v - 40, 0, 150, 90, 5, top_extra=first)
    sc.text(doc[0] + 20, 150, "proposal.md", 16, "ink", 600, "middle", mono=True)
    sc.text(doc[0] + 20, 169, "1re ligne : Source : ticket PROJ-123", 14, "muted", None, "middle")
    cap = ("D'un ticket Jira à un plan : vous nommez le ticket, Claude le lit une fois dans Jira (en pointillés : hors de Compagnon) "
           "sans le modifier, puis écrit le plan, qui cite le ticket dès sa première ligne.")
    return sc, cap


# 3. Inside a plan: four files standing in the change's folder, each with its reader.
def plan():
    sc = Scene("plan", 760, 440, "files",
               "Dans un plan, le dossier _compagnon/changes/<nom>/ contient quatre fichiers, à lire dans l'ordre, chacun devant son lecteur : 1, la proposition (proposal.md), le pourquoi et le quoi, pour tous ; 2, les spécifications (specs/), ce que fera le produit, pour les testeurs ; 3, la conception (design.md), le comment et les risques, pour les développeurs ; 4, les tâches (tasks.md), chacune avec son test, pour Claude. La plupart des lecteurs s'arrêtent après le premier.",
               372, 80)
    # The folder: an open tray, long along the rising axis.
    fu, fv, fw, fd = 0, 0, 70, 420
    sc.box(fu, fv, 0, fw, fd, 14)
    readers = [["you", "neutral", "neutral"], ["neutral"], ["neutral"], ["claude"]]
    for i in range(4):
        v0 = fd - 30 - 82 - i * 100
        # A file standing up, its face towards the viewer.
        lines = "".join(f'<line x1="10" y1="{f(26+k*11)}" x2="{f(64-(k == 3)*18)}" y2="{f(26+k*11)}" style="stroke:var(--dg-line)" stroke-width="1.5" stroke-linecap="round"/>' for k in range(4))
        num = f'<text x="10" y="18" font-size="14" font-weight="700" style="fill:var(--dg-ink)">{i+1}</text>'
        sc.box(fu + 22, v0, 14, 8, 82, 78, shadow=False, right_extra=num + lines)
        # Its readers, in front of the folder.
        gx, gy = sc.W(fu + fw + 70, v0 + 40, 0)
        for k, who in enumerate(readers[i]):
            sc.person(gx + k * 16 - 6, gy + k * 6, who)
    rows = [("La proposition", "le pourquoi et le quoi", "proposal.md · pour tous"),
            ("Les spécifications", "ce que fera le produit", "specs/ · pour les testeurs"),
            ("La conception", "le comment, les risques", "design.md · pour les développeurs"),
            ("Les tâches", "chacune avec son test", "tasks.md · pour Claude")]
    for i, (a, b, c) in enumerate(rows):
        x, y = 470 + (i % 2) * 150, 40 + (i // 2) * 0
    # Legend: one column on the right, numbered like the files.
    for i, (a, b, c) in enumerate(rows):
        x, y = 556, 128 + i * 66
        sc.add(f'<circle cx="{x}" cy="{y-5}" r="12" style="fill:var(--dg-bg);{OUT}"/>'
               f'<text x="{x}" y="{y}" text-anchor="middle" font-size="14" font-weight="700" style="fill:var(--dg-ink)">{i+1}</text>')
        sc.text(x + 20, y, a, 15, "ink", 600)
        sc.text(x + 20, y + 18, b, 14)
        sc.text(x + 20, y + 36, c.split(" · ")[1], 14)
    sc.text(24, 408, "_compagnon/changes/&lt;nom&gt;/", 14, "ink", 600, mono=True)
    sc.text(24, 426, "le dossier du changement : proposal.md, specs/, design.md, tasks.md", 14)
    sc.text(556, 48, "La plupart s'arrêtent", 14, "ink", 600)
    sc.text(556, 66, "après le premier.", 14, "ink", 600)
    cap = ("Dans un plan : quatre fichiers courts dans le dossier du changement, numérotés dans l'ordre de lecture, chacun devant son lecteur. "
           "Le premier est pour tous ; plus on avance, plus c'est technique.")
    return sc, cap


# 4. The crate graph: a building whose floors rest on what they depend on.
def crates():
    sc = Scene("crates", 760, 470, "stack",
               "Le graphe des modules, comme un immeuble dont chaque étage repose sur ceux dont il dépend : compagnon-cli, la coquille, au dernier étage ; compagnon-agents, la cible Claude Code ; compagnon-engine, le disque via des ports ; compagnon-core, pur, en fondation, qui ne dépend de rien. compagnon-evals, une annexe en pointillés hors du binaire, repose sur compagnon-core seulement.",
               300, 200)
    W_, D_, hc = 220, 170, 50
    win = lambda n, h: "".join(f'<rect x="{14+i*26}" y="{h/2-8}" width="14" height="16" style="fill:var(--dg-front);{OUT}"/>' for i in range(n))
    sc.box(0, 0, 0, W_, D_, hc, tag="fondation", right_extra="")
    floors = [("compagnon-engine", "disque, via des ports"), ("compagnon-agents", "cible Claude Code"),
              ("compagnon-cli", "la coquille")]
    z, lw, lh = hc + 5, 120, 42
    for name, role in floors:
        sc.box(0, 0, z, lw, D_, lh, shadow=False, right_extra=win(5, lh), left="front")
        rx, ry = sc.W(lw, 0, z + lh / 2)
        sc.add(f'<line x1="{f(rx+8)}" y1="{f(ry)}" x2="{f(rx+30)}" y2="{f(ry)}" style="stroke:var(--dg-line)" stroke-width="1.5"/>')
        sc.text(rx + 38, ry - 2, name, 16, "ink", 600, mono=True)
        sc.text(rx + 38, ry + 17, role, 14)
        z += lh + 5
    # A small Claude figure on the roof: Claude Code runs the whole.
    rx, ry = sc.W(60, 60, z - 5)
    sc.person(rx, ry, "claude")
    # The annex: outside the binary.
    sc.box(150, 10, hc, 56, 56, 28, dashed=True, shadow=False)
    qx, qy = sc.W(206, 38, hc + 14)
    sc.add(f'<line x1="{f(qx+8)}" y1="{f(qy)}" x2="{f(qx+30)}" y2="{f(qy)}" style="stroke:var(--dg-line)" stroke-width="1.5"/>')
    sc.text(qx + 38, qy - 2, "compagnon-evals", 16, "ink", 600, mono=True)
    sc.text(qx + 38, qy + 17, "annexe, hors du binaire", 14)
    rx, ry = sc.W(W_, 40, 12)
    sc.add(f'<line x1="{f(rx+6)}" y1="{f(ry+4)}" x2="{f(rx+30)}" y2="{f(ry+18)}" style="stroke:var(--dg-line)" stroke-width="1.5"/>')
    sc.text(rx + 38, ry + 24, "compagnon-core", 16, "ink", 600, mono=True)
    sc.text(rx + 38, ry + 43, "pur, sans E/S · ne dépend de rien", 14)
    cap = ("Le graphe des modules, comme un immeuble : chaque étage repose sur ceux dont il dépend, jusqu'à la fondation compagnon-core, "
           "qui ne dépend de rien. L'annexe compagnon-evals, en pointillés, est hors du binaire. Cargo refuse de compiler un cycle.")
    return sc, cap


TOKENS = {
    "light": {"bg": "#ffffff", "ink": "#00263a", "muted": "#4f6670", "line": "#567079",
              "you": "#e0421f", "you-text": "#c4361b", "claude": "#004c66",
              "top": "#ffffff", "front": "#f4f8f9", "side": "#e8eef1", "outline": "#00394d",
              "grid": "#e9eef0", "shadow": "#e6ebed", "screen": "#00263a", "term": "#00c39b",
              "coral": "#ff5331", "navy": "#004c66", "on-accent": "#00263a", "on-navy": "#ffffff"},
    "dark": {"bg": "#00394d", "ink": "#f2f7f8", "muted": "#b4c8cf", "line": "#a7c6d1",
             "you": "#ff8a70", "you-text": "#ffa390", "claude": "#7cc8e2",
             "top": "#0f526a", "front": "#0b4a61", "side": "#083f53", "outline": "#a7c6d1",
             "grid": "#0a4458", "shadow": "#002f40", "screen": "#00263a", "term": "#3fd9b6",
             "coral": "#ff5331", "navy": "#004c66", "on-accent": "#00263a", "on-navy": "#ffffff"},
}


def tokens(theme):
    return "\n".join(f"  --dg-{k}: {v};" for k, v in TOKENS[theme].items())


def page():
    figs = [("Le parcours", workflow()), ("Du ticket Jira au plan", jira()),
            ("Dans un plan", plan()), ("Le graphe des modules", crates())]
    sections = []
    for title, (sc, cap) in figs:
        pair = []
        for theme in ("light", "dark"):
            svg = sc.svg().replace(f'"dg-{sc.name}-', f'"dg-{sc.name}-{theme}-').replace(f'#dg-{sc.name}-', f'#dg-{sc.name}-{theme}-')
            pair.append(f'<div class="theme {theme}"><p class="tag">{"Clair" if theme == "light" else "Sombre"}</p>'
                        f'<figure class="diagram"><div class="scroll" tabindex="0" role="region" aria-label="Schéma, défilable">\n{svg}\n</div>\n'
                        f'<figcaption>{cap}</figcaption></figure></div>')
        sections.append(f'<section><h2>{title}</h2><div class="pair">{"".join(pair)}</div></section>')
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
<h1>Schémas isométriques — maquette v3, une scène par schéma</h1>
<p>Chaque schéma devient une petite maquette : des personnages (corail pour vous, bleu nuit pour Claude, gris pour les autres lecteurs), des objets reconnaissables et un rail qui relie les étapes. Les règles de la v2 restent : une couleur par acteur, le pointillé pour ce qui est hors de Compagnon, le texte important écrit droit.</p>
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
