#!/usr/bin/env python3
"""Builds office.html: scene A (the journey of a change) as three SVG panels,
drawn by hand in the style of the image the owner generated: an office,
the user in a navy hoodie, Claude as a small white robot colleague with
terracotta ear-cups. Flat colours, no gradient, blur or filter; the speech
and the labels are real text, so they can be translated and read aloud.
"""

from pathlib import Path

SK = 'stroke:var(--o-line)" stroke-width="2.4" stroke-linejoin="round" stroke-linecap="round'


def room(extra=""):
    """The office: wall, window, clock, shelf with a plant and binders."""
    s = '<rect width="400" height="300" style="fill:var(--o-wall)"/>'
    # Window.
    s += (f'<rect x="268" y="18" width="116" height="92" rx="3" style="fill:var(--o-sky);{SK}" stroke-width="4"/>'
          '<circle cx="356" cy="42" r="10" style="fill:var(--o-sun)"/><circle cx="361" cy="38" r="9" style="fill:var(--o-moon-cut)"/>'
          + "".join(f'<path d="M356,{42+dy} l0,{s2}" style="stroke:var(--o-rays)" stroke-width="2.4" stroke-linecap="round"/>'
                    for dy, s2 in ((-16, -5), (16, 5)))
          + '<path d="M290,64 c-8,0 -8,-10 0,-10 c2,-8 14,-8 16,0 c8,0 8,10 0,10 z" style="fill:var(--o-cloud)"/>'
          f'<path d="M326,18 V110 M268,64 H384" style="stroke:var(--o-frame)" stroke-width="5"/>'
          f'<rect x="268" y="18" width="116" height="92" rx="3" style="fill:none;{SK}" stroke-width="2.4"/>'
          f'<rect x="262" y="110" width="128" height="7" rx="2" style="fill:var(--o-frame);{SK}" stroke-width="2"/>')
    # Clock.
    s += (f'<circle cx="208" cy="46" r="22" style="fill:var(--o-paper);{SK}" stroke-width="3"/>'
          f'<path d="M208,46 V32 M208,46 L218,52" style="{SK}" stroke-width="2.6"/>')
    # Shelf, binders, plant.
    s += f'<rect x="10" y="86" width="132" height="8" rx="2" style="fill:var(--o-wood);{SK}"/>'
    for i, c in enumerate(("navy", "blue", "navy", "yellow")):
        s += f'<rect x="{88+i*11}" y="{56+(i == 3)*4}" width="10" height="{30-(i == 3)*4}" rx="1.5" style="fill:var(--o-{c});{SK}" stroke-width="1.8"/>'
    s += f'<path d="M40,86 h26 l-3,-16 h-20 z" style="fill:var(--o-pot);{SK}"/>'
    for (cx, cy, rx, ry, rot) in ((40, 62, 9, 5, -30), (56, 56, 9, 5, 30), (48, 50, 8, 5, -80), (30, 70, 8, 4, -10),
                                  (64, 66, 8, 4, 20), (28, 100, 6, 4, -60), (24, 116, 6, 4, -40), (30, 130, 5, 3.5, -70)):
        s += f'<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" transform="rotate({rot} {cx} {cy})" style="fill:var(--o-leaf);{SK}" stroke-width="1.6"/>'
    s += f'<path d="M34,82 Q24,100 28,132" style="fill:none;stroke:var(--o-leaf-dark)" stroke-width="2"/>'
    return s + extra


def board(x=222, y=112, items=False):
    s = (f'<path d="M{x+8},{y+92} L{x},{y+128} M{x+62},{y+92} L{x+70},{y+128} M{x+35},{y+92} V{y+128}" style="{SK}" stroke-width="3.4"/>'
         f'<path d="M{x+8},{y+92} L{x},{y+128} M{x+62},{y+92} L{x+70},{y+128}" style="stroke:var(--o-wood)" stroke-width="1.6"/>'
         f'<rect x="{x}" y="{y}" width="70" height="92" rx="3" style="fill:var(--o-board);{SK}" stroke-width="3"/>'
         f'<rect x="{x+18}" y="{y-6}" width="12" height="8" rx="2" style="fill:var(--o-wood);{SK}" stroke-width="1.6"/>'
         f'<rect x="{x+40}" y="{y-6}" width="12" height="8" rx="2" style="fill:var(--o-wood);{SK}" stroke-width="1.6"/>')
    return s


def cabinet(x=322, y=126, open_drawer=False):
    s = f'<rect x="{x}" y="{y}" width="66" height="120" rx="3" style="fill:var(--o-metal);{SK}"/>'
    for i in range(3):
        yy = y + 8 + i * 37
        if open_drawer and i == 0:
            continue
        s += (f'<rect x="{x+7}" y="{yy}" width="52" height="31" rx="2" style="fill:var(--o-metal-front);{SK}" stroke-width="1.8"/>'
              f'<rect x="{x+25}" y="{yy+10}" width="16" height="6" rx="1" style="fill:var(--o-paper);{SK}" stroke-width="1.6"/>')
    if open_drawer:
        s += (f'<rect x="{x+4}" y="{y+4}" width="58" height="10" rx="1" style="fill:var(--o-file);{SK}" stroke-width="1.6"/>'
              f'<path d="M{x-6},{y+12} H{x+58} L{x+66},{y+40} H{x+2} Z" style="fill:var(--o-metal-front);{SK}"/>'
              f'<rect x="{x+22}" y="{y+22}" width="18" height="7" rx="1" style="fill:var(--o-paper);{SK}" stroke-width="1.6"/>')
    return s


def desk(extra=""):
    s = (f'<rect x="-4" y="228" width="408" height="14" rx="3" style="fill:var(--o-desk);{SK}"/>'
         f'<rect x="6" y="242" width="388" height="62" style="fill:var(--o-desk-front);{SK}"/>'
         '<path d="M6,272 H394" style="stroke:var(--o-desk-line)" stroke-width="2"/>')
    return extra + s


def mug(x, y=228):
    return (f'<path d="M{x-11},{y-24} H{x+11} V{y-3} Q{x},{y+2} {x-11},{y-3} Z" style="fill:var(--o-paper);{SK}"/>'
            f'<path d="M{x+11},{y-18} q9,0 9,6 q0,6 -9,6" style="fill:none;{SK}"/>'
            f'<ellipse cx="{x}" cy="{y-24}" rx="11" ry="3" style="fill:var(--o-coffee);{SK}" stroke-width="1.6"/>')


def laptop_closed(x, y=228):
    return (f'<path d="M{x-36},{y-2} L{x-26},{y-38} H{x+26} L{x+30},{y-2} Z" style="fill:var(--o-laptop);{SK}"/>'
            f'<path d="M{x-44},{y-1} H{x+40}" style="{SK}" stroke-width="5"/>')


def laptop_code(x, y=228):
    s = (f'<path d="M{x-38},{y-4} L{x-30},{y-52} H{x+38} L{x+34},{y-4} Z" style="fill:var(--o-screen);{SK}"/>'
         f'<path d="M{x-48},{y-1} H{x+44}" style="{SK}" stroke-width="5"/>'
         f'<text x="{x-14}" y="{y-34}" font-size="13" font-weight="700" class="mono" style="fill:var(--o-code)">&lt;/&gt;</text>')
    for i, (dx, w) in enumerate(((-22, 26), (-14, 36), (-22, 20))):
        s += f'<path d="M{x+dx},{y-24+i*7} h{w}" style="stroke:var(--o-code)" stroke-width="2.8" stroke-linecap="round"/>'
    return s


def sheets(x, y=228, n=5):
    s = ""
    for i in range(n):
        s += f'<path d="M{x-2+i*0.6},{y-2-i*4} h44 l-3,-4 h-44 z" style="fill:var(--o-paper);{SK}" stroke-width="1.6"/>'
    return s


def person(x, y, pose="ask", standing=False, k=1.18):
    """The user in a navy hoodie; (x, y) is the base of the torso (hidden by the desk)."""
    s = f'<g transform="translate({x} {y}) scale({k})">'
    s += f'<path d="M-36,4 C-38,-40 -26,-62 0,-62 C26,-62 38,-40 36,4 Z" style="fill:var(--o-you);{SK}"/>'
    s += f'<path d="M-16,-60 C-14,-48 14,-48 16,-60" style="fill:var(--o-you-dark);{SK}" stroke-width="2"/>'
    s += '<path d="M-6,-50 V-34 M6,-50 V-34" style="stroke:var(--o-strings)" stroke-width="2" stroke-linecap="round"/>'
    if pose == "ask":
        s += (f'<path d="M26,-40 Q48,-26 62,-38" style="fill:none;{SK}" stroke-width="13"/><path d="M26,-40 Q48,-26 62,-38" style="fill:none;stroke:var(--o-you)" stroke-width="8"/>'
              f'<path d="M60,-38 q8,-10 18,-6 q-4,4 -8,4 q8,0 8,6 q-10,4 -16,0 z" style="fill:var(--o-skin);{SK}" stroke-width="2"/>')
    if pose == "point":
        s += (f'<path d="M26,-42 Q50,-56 70,-66" style="fill:none;{SK}" stroke-width="13"/><path d="M26,-42 Q50,-56 70,-66" style="fill:none;stroke:var(--o-you)" stroke-width="8"/>'
              f'<path d="M66,-70 l14,-6 l2,4 l-12,6 z M64,-64 a6,6 0 1 0 8,-6" style="fill:var(--o-skin);{SK}" stroke-width="2"/>')
        s += (f'<path d="M-26,-36 Q-6,-26 2,-34" style="fill:none;{SK}" stroke-width="13"/><path d="M-26,-36 Q-6,-26 2,-34" style="fill:none;stroke:var(--o-you)" stroke-width="8"/>'
              f'<path d="M0,-40 q6,-2 8,4 q-2,6 -8,4 z M4,-44 v-8 q4,-2 5,2 v8" style="fill:var(--o-skin);{SK}" stroke-width="2"/>')
    if pose == "chin":
        s += (f'<path d="M24,-30 Q24,-58 6,-78" style="fill:none;{SK}" stroke-width="13"/><path d="M24,-30 Q24,-58 6,-78" style="fill:none;stroke:var(--o-you)" stroke-width="8"/>'
              f'<circle cx="4" cy="-80" r="7" style="fill:var(--o-skin);{SK}" stroke-width="2"/>')
    s += f'<rect x="-8" y="-72" width="16" height="12" style="fill:var(--o-skin)"/>'
    s += f'<circle cx="0" cy="-92" r="24" style="fill:var(--o-skin);{SK}"/>'
    s += f'<circle cx="-24" cy="-90" r="5" style="fill:var(--o-skin);{SK}" stroke-width="2"/>'
    s += (f'<path d="M-26,-96 C-30,-122 -8,-130 6,-124 C16,-130 32,-118 26,-100 C24,-108 18,-110 14,-106 '
          f'C8,-112 -6,-110 -10,-104 C-14,-108 -20,-104 -22,-96 Z" style="fill:var(--o-hair);{SK}"/>')
    s += '<circle cx="-7" cy="-92" r="2.6" style="fill:var(--o-line)"/><circle cx="9" cy="-92" r="2.6" style="fill:var(--o-line)"/>'
    s += '<path d="M-8,-104 q4,-3 7,-1 M5,-105 q4,-2 8,1" style="fill:none;stroke:var(--o-hair)" stroke-width="2.4" stroke-linecap="round"/>'
    s += f'<path d="M-6,-80 Q2,-73 10,-80" style="fill:var(--o-paper);{SK}" stroke-width="2"/>'
    s += '<ellipse cx="-14" cy="-84" rx="4" ry="2.4" style="fill:var(--o-cheek)"/><ellipse cx="16" cy="-84" rx="4" ry="2.4" style="fill:var(--o-cheek)"/>'
    return s + "</g>"


def robot(x, y, pose="write", k=1.18):
    """Claude: a small white robot colleague with terracotta ear-cups; (x, y) is the base of its body."""
    s = f'<g transform="translate({x} {y}) scale({k})">'
    s += f'<path d="M-30,4 C-32,-36 -22,-54 0,-54 C22,-54 32,-36 30,4 Z" style="fill:var(--o-robot);{SK}"/>'
    s += f'<path d="M-30,4 C-31,-20 -27,-34 -20,-44 C-24,-24 -22,-10 -18,4 Z" style="fill:var(--o-robot-shade)"/>'
    s += f'<circle cx="0" cy="-26" r="8" style="fill:var(--o-claude);{SK}" stroke-width="2"/>'
    if pose == "write":
        s += (f'<path d="M-24,-30 Q-30,-8 -8,-6" style="fill:none;{SK}" stroke-width="12"/><path d="M-24,-30 Q-30,-8 -8,-6" style="fill:none;stroke:var(--o-robot)" stroke-width="7"/>'
              f'<circle cx="-6" cy="-6" r="6" style="fill:var(--o-robot);{SK}" stroke-width="2"/>'
              f'<path d="M-4,-8 L-16,-26" style="stroke:var(--o-blue)" stroke-width="3.2" stroke-linecap="round"/>')
    if pose == "type":
        s += (f'<path d="M-24,-30 Q-34,-10 -40,-8" style="fill:none;{SK}" stroke-width="12"/><path d="M-24,-30 Q-34,-10 -40,-8" style="fill:none;stroke:var(--o-robot)" stroke-width="7"/>'
              f'<circle cx="-42" cy="-8" r="6" style="fill:var(--o-robot);{SK}" stroke-width="2"/>'
              f'<path d="M24,-30 Q30,-12 22,-8" style="fill:none;{SK}" stroke-width="12"/><path d="M24,-30 Q30,-12 22,-8" style="fill:none;stroke:var(--o-robot)" stroke-width="7"/>')
    s += f'<circle cx="0" cy="-82" r="32" style="fill:var(--o-robot);{SK}"/>'
    s += f'<path d="M-30,-86 C-28,-104 -14,-112 0,-113 C-16,-108 -24,-98 -26,-80 Z" style="fill:var(--o-robot-shade)"/>'
    s += f'<rect x="-22" y="-98" width="44" height="30" rx="14" style="fill:var(--o-visor);{SK}"/>'
    s += '<path d="M-14,-82 q5,-8 10,0 M4,-82 q5,-8 10,0" style="fill:none;stroke:var(--o-eyes)" stroke-width="3.4" stroke-linecap="round"/>'
    s += f'<rect x="-42" y="-96" width="14" height="28" rx="7" style="fill:var(--o-claude);{SK}"/>'
    s += f'<rect x="28" y="-96" width="14" height="28" rx="7" style="fill:var(--o-claude);{SK}"/>'
    return s + "</g>"


def bubble(x, y, w, lines, tail):
    h = 16 + 19 * len(lines)
    tx, ty = tail
    txt = "".join(f'<text x="{x+w/2}" y="{y+26+i*19}" text-anchor="middle" font-size="15" font-weight="700" style="fill:var(--o-ink-on-paper)">{s}</text>'
                  for i, s in enumerate(lines))
    return (f'<path d="M{x+18},{y} H{x+w-18} Q{x+w},{y} {x+w},{y+18} V{y+h-18} Q{x+w},{y+h} {x+w-18},{y+h} H{tx+14} L{tx},{ty} L{tx+2},{y+h} '
            f'H{x+18} Q{x},{y+h} {x},{y+h-18} V{y+18} Q{x},{y} {x+18},{y} Z" style="fill:var(--o-paper);{SK}"/>{txt}')


def check(x, y, r=13):
    return (f'<circle cx="{x}" cy="{y}" r="{r}" style="fill:var(--o-green);{SK}"/>'
            f'<path d="M{x-6},{y} l4,5 l9,-10" style="fill:none;stroke:var(--o-paper)" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round"/>')


def marks(x, y, tone="yellow", rot=0):
    return (f'<g transform="rotate({rot} {x} {y})">' + "".join(
        f'<path d="M{x+dx},{y} l{lx},{ly}" style="stroke:var(--o-{tone})" stroke-width="3.4" stroke-linecap="round"/>'
        for dx, lx, ly in ((0, -4, -12), (10, 0, -14), (20, 4, -12))) + "</g>")


def arrow(d, tone, name):
    return (f'<path d="{d}" style="fill:none;stroke:var(--o-{tone})" stroke-width="3.6" stroke-linecap="round" '
            f'stroke-dasharray="{"7 6" if tone == "you-arrow" else "none"}" marker-end="url(#{name}-{tone})"/>')


def panel(name, aria, body):
    tips = "".join(f'<marker id="{name}-{t}" viewBox="0 0 10 10" refX="6" refY="5" markerWidth="4" markerHeight="4" orient="auto">'
                   f'<path d="M0,0 L10,5 L0,10 z" style="fill:var(--o-{t})"/></marker>' for t in ("you-arrow", "claude"))
    return (f'<svg viewBox="0 0 400 300" role="img" aria-label="{aria}"><defs>{tips}</defs>{body}</svg>')


def a1(n):
    b = room() + board() + cabinet()
    b += person(86, 238, "ask")
    b += robot(268, 238, "write")
    b += desk(mug(40) + laptop_closed(150) + f'<path d="M210,226 L246,214 L282,224 L246,236 Z" style="fill:var(--o-paper);{SK}" stroke-width="1.8"/>' + sheets(300))
    b += bubble(110, 24, 150, ["« Ajoute un", "mode sombre »"], (128, 104))
    b += marks(220, 112, "yellow", 20)
    return panel(n, "Vous demandez à Claude, votre collègue, d'ajouter un mode sombre ; Claude rédige le plan à côté de vous.", b)


def a2(n):
    b = room() + cabinet()
    b += board(196, 100)
    b += (f'<rect x="204" y="112" width="26" height="34" rx="1" style="fill:var(--o-paper);{SK}" stroke-width="1.6"/>'
          f'<rect x="236" y="112" width="26" height="34" rx="1" style="fill:var(--o-paper);{SK}" stroke-width="1.6"/>'
          + "".join(f'<path d="M{208+k*32},{122+i*6} h18" style="stroke:var(--o-doc-line)" stroke-width="1.8"/>' for k in range(2) for i in range(4))
          + '<circle cx="217" cy="112" r="3.5" style="fill:var(--o-blue)"/><circle cx="249" cy="112" r="3.5" style="fill:var(--o-yellow)"/>'
          + f'<g transform="rotate(-10 236 168)"><rect x="210" y="156" width="54" height="22" rx="4" style="fill:var(--o-board);stroke:var(--o-stamp)" stroke-width="3.2"/>'
          '<text x="237" y="173" text-anchor="middle" font-size="15" font-weight="700" style="fill:var(--o-stamp)">OK</text></g>'
          + check(268, 104))
    b += robot(60, 240, "rest")
    b += person(146, 206, "point")
    b += marks(138, 60, "green", -20)
    b += desk(sheets(300, n=4))
    b += arrow("M232,214 C200,236 150,236 104,214", "you-arrow", n)
    b += (f'<rect x="112" y="252" width="100" height="26" rx="13" style="fill:var(--o-paper);{SK}" stroke-width="2"/>'
          '<text x="162" y="270" text-anchor="middle" font-size="14" font-weight="700" style="fill:var(--o-stamp)">corrections</text>')
    return panel(n, "Au tableau, vous approuvez le plan d'un tampon, ou vous demandez des corrections, qui le renvoient à Claude.", b)


def a3(n):
    b = room() + board(208, 112) + cabinet(320, 126, open_drawer=True)
    b += (f'<g transform="rotate(8 352 116)"><rect x="338" y="92" width="28" height="36" rx="1" style="fill:var(--o-paper);{SK}" stroke-width="1.8"/>'
          + "".join(f'<path d="M343,{102+i*6} h18" style="stroke:var(--o-doc-line)" stroke-width="1.8"/>' for i in range(4)) + "</g>")
    b += person(84, 236, "chin")
    b += robot(196, 236, "type")
    b += desk(mug(30) + laptop_code(232) + sheets(290, n=3))
    b += check(270, 150, 12)
    b += marks(178, 132, "green", -15)
    b += arrow("M276,176 C292,140 310,118 332,114", "claude", n)
    return panel(n, "Claude réalise le changement à son ordinateur et le teste ; puis il range le plan dans l'armoire, avec le code.", b)


TOKENS = {
    "day": {"wall": "#f6ece4", "sky": "#9fd3f2", "sun": "#ffd23f", "moon-cut": "transparent", "rays": "#ffd23f", "cloud": "#ffffff",
            "frame": "#ffffff", "paper": "#ffffff", "line": "#22303b", "wood": "#c98a50", "navy": "#1f3f6e", "blue": "#2d6cb5",
            "yellow": "#ffc13b", "pot": "#ffffff", "leaf": "#7cc243", "leaf-dark": "#4f8f2a", "board": "#fbfbfb", "metal": "#b9c2c9",
            "metal-front": "#d7dde1", "file": "#ffd35a", "desk": "#e9a865", "desk-front": "#d9904f", "desk-line": "#c27a3c",
            "coffee": "#4a2c1d", "laptop": "#9aa3ab", "screen": "#1f2933", "code": "#4cd964", "you": "#26334a", "you-dark": "#1b2638",
            "strings": "#ffffff", "skin": "#f7c9a3", "hair": "#8a5a32", "cheek": "#f2a488", "robot": "#ffffff", "robot-shade": "#dfe6ec",
            "visor": "#1d2a3a", "eyes": "#ffffff", "claude": "#d97757", "green": "#2fb34a", "stamp": "#1f3f6e", "doc-line": "#a9b4bd",
            "you-arrow": "#1f3f6e", "you-ink": "#1f3f6e", "ink-on-paper": "#22303b", "bg": "#ffffff", "text": "#22303b", "muted": "#55636d"},
    "night": {"wall": "#22394a", "sky": "#0e1c2b", "sun": "#f4f1d0", "moon-cut": "#0e1c2b", "rays": "transparent", "cloud": "#2a4458",
              "frame": "#c9d3da", "paper": "#ffffff", "line": "#0d1822", "wood": "#9c6a3e", "navy": "#1f3f6e", "blue": "#2d6cb5",
              "yellow": "#ffc13b", "pot": "#e8eef1", "leaf": "#5ea535", "leaf-dark": "#3f7522", "board": "#e9edf0", "metal": "#7f8b94",
              "metal-front": "#a3adb4", "file": "#ffd35a", "desk": "#b97d48", "desk-front": "#a56b3a", "desk-line": "#8d5a2f",
              "coffee": "#4a2c1d", "laptop": "#7c858d", "screen": "#0d1822", "code": "#4cd964", "you": "#7cc8e2", "you-dark": "#5aa9c6",
              "strings": "#ffffff", "skin": "#f7c9a3", "hair": "#8a5a32", "cheek": "#f2a488", "robot": "#ffffff", "robot-shade": "#cfd8df",
              "visor": "#1d2a3a", "eyes": "#ffffff", "claude": "#d97757", "green": "#2fb34a", "stamp": "#1f3f6e", "doc-line": "#a9b4bd",
              "you-arrow": "#7cc8e2", "you-ink": "#7cc8e2", "ink-on-paper": "#22303b", "bg": "#00394d", "text": "#f2f7f8", "muted": "#b4c8cf"},
}

STEPS = [
    ("1", "you", "Vous demandez", "en quelques mots, comme à un collègue ; Claude rédige le plan."),
    ("2", "you", "Vous approuvez", "le plan au tableau, ou vous demandez des corrections."),
    ("3", "claude", "Claude réalise", "et teste, puis range le plan avec le code."),
]


def page():
    css_tokens = "".join(f".{t} {{" + "".join(f"--o-{k}:{v};" for k, v in TOKENS[t].items()) + "}\n" for t in TOKENS)
    blocks = []
    for theme, label in (("day", "Journée (thème clair)"), ("night", "Soirée (thème sombre)")):
        panels = "".join(
            f'<figure class="panel">{fn(f"{theme}-a{i+1}")}<figcaption><span class="n {who}">{n}</span><b>{title}</b> {sub}</figcaption></figure>'
            for i, (fn, (n, who, title, sub)) in enumerate(zip((a1, a2, a3), STEPS)))
        blocks.append(f'<section class="{theme}"><p class="tag">{label}</p><div class="strip">{panels}</div></section>')
    return f"""<!doctype html>
<html lang="fr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Scène au bureau</title>
<link href="https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@600;700&family=IBM+Plex+Sans:wght@400;600;700&display=swap" rel="stylesheet">
<style>
{css_tokens}
body {{ margin: 0; background: #f4f6f7; color: #22303b; font-family: "IBM Plex Sans", system-ui, sans-serif; line-height: 1.45; }}
main {{ max-width: 1300px; margin: 0 auto; padding: 24px 16px 64px; }}
h1 {{ font-size: 1.5rem; margin: 0 0 6px; }}
header p {{ margin: 0; max-width: 80ch; color: #55636d; }}
section {{ margin-top: 28px; padding: 16px; border-radius: 14px; background: var(--o-bg); color: var(--o-text); }}
.tag {{ margin: 0 0 10px; font-size: .8rem; font-weight: 700; letter-spacing: .12em; text-transform: uppercase; color: var(--o-muted); }}
.strip {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr)); gap: 14px; }}
.panel {{ margin: 0; min-width: 0; }}
.panel svg {{ display: block; width: 100%; height: auto; border-radius: 14px; border: 2px solid #22303b; }}
.panel figcaption {{ margin-top: 8px; font-size: .95rem; }}
.panel b {{ font-weight: 700; }}
.n {{ display: inline-grid; place-items: center; width: 24px; height: 24px; border-radius: 50%; margin-right: 6px; font-weight: 700; font-size: .85rem; border: 2px solid #22303b; }}
.n.you {{ background: #1f3f6e; color: #fff; }}
.n.claude {{ background: #d97757; color: #22303b; }}
svg text {{ font-family: "IBM Plex Sans", system-ui, sans-serif; }}
svg .mono {{ font-family: "IBM Plex Mono", ui-monospace, monospace; }}
</style></head>
<body><main>
<header><h1>Scène A dessinée en SVG — même style, fait à la main</h1>
<p>Trois panneaux, chacun une image à part : ils s'alignent sur ordinateur et s'empilent sur téléphone. Le texte de la bulle et des légendes est du vrai texte, traduisible et lu par les lecteurs d'écran. Le soir, le même bureau, couleurs à plat.</p></header>
{"".join(blocks)}
</main></body></html>
"""


if __name__ == "__main__":
    out = Path(__file__).with_name("office.html")
    out.write_text(page(), encoding="utf-8")
    print(out)
