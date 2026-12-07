import base64, re, pathlib
REPO = pathlib.Path(__file__).resolve().parents[4]
OUT = pathlib.Path(__file__).with_name('index.html')
font = lambda n: base64.b64encode((REPO/'docs/theme/fonts'/n).read_bytes()).decode()
FONTS = ''.join(f"@font-face{{font-family:'IBM Plex Sans';font-weight:{w};src:url(data:font/woff2;base64,{font(f)}) format('woff2');}}"
                for w, f in [(400,'IBMPlexSans-Regular.woff2'),(600,'IBMPlexSans-SemiBold.woff2'),(700,'IBMPlexSans-Bold.woff2')])

def current(md, idx=0):
    t = (REPO/md).read_text()
    figs = re.findall(r'<svg .*?</svg>', t, re.S)
    return figs[idx]

# ---- the proposal: drawn in the training's style -------------------------
def steps_svg(theme):
    # theme: 'screen' (the training's teal screen) or 'paper' (light page)
    st = [('1','Vous','Demander',['avec vos mots'],'you'),
          ('2','Claude','Planifier',['pourquoi, quoi,','comment, tâches'],'claude'),
          ('3','Vous','Approuver',['ou demander des','corrections'],'you'),
          ('4','Claude','Réaliser',['tâche par tâche,','testé'],'claude'),
          ('5','Conservé','Classer',['le plan reste','avec le code'],'kept')]
    out = ['<svg viewBox="0 0 760 176" role="img" aria-label="Cinq étapes : vous demandez ; Claude planifie ; vous approuvez ; Claude réalise ; la modification est classée.">',
           '<defs><marker id="a-%s" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0,0 L10,5 L0,10 z" class="arrowhead"/></marker></defs>' % theme]
    x = 4
    for i,(n,who,title,sub,kind) in enumerate(st):
        w = 140 if kind=='kept' else 132
        cx = x + w/2
        label = f'{n} · {who}'
        pw = 18 + 7.4*len(label)
        out.append(f'<g class="st {kind}">')
        out.append(f'<rect class="box" x="{x}" y="30" width="{w}" height="138" rx="14"/>')
        out.append(f'<rect class="pill" x="{x+14}" y="18" width="{pw:.0f}" height="24" rx="12"/>')
        out.append(f'<text class="pill-text" x="{x+14+pw/2:.0f}" y="34.5" text-anchor="middle">{label}</text>')
        out.append(f'<text class="title" x="{x+16}" y="88">{title}</text>')
        for j,s in enumerate(sub):
            out.append(f'<text class="sub" x="{x+16}" y="{114+j*18}">{s}</text>')
        out.append('</g>')
        if i < 4:
            out.append(f'<line class="arrow" x1="{x+w+3}" y1="99" x2="{x+w+17}" y2="99" marker-end="url(#a-{theme})"/>')
        x += w + 21
    out.append('</svg>')
    return '\n'.join(out)

def plan_svg(theme):
    files = [('La proposition','le pourquoi et le quoi','proposal.md','pour tous','you','Commencez ici'),
             ('Les spécifications','ce que fera le produit','specs/','pour les testeurs','claude',None),
             ('La conception','le comment, les risques','design.md','pour les développeurs','claude',None),
             ('Les tâches','chacune avec son test','tasks.md','pour Claude','claude',None)]
    out = ['<svg viewBox="0 0 760 200" role="img" aria-label="Dans un plan, quatre fichiers dans l\'ordre de lecture : la proposition, pour tous ; les spécifications ; la conception ; les tâches.">',
           '<defs><marker id="b-%s" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0,0 L10,5 L0,10 z" class="arrowhead"/></marker></defs>' % theme]
    x = 4
    for i,(t,s,f,who,kind,badge) in enumerate(files):
        w = 172
        out.append(f'<g class="st {kind}">')
        out.append(f'<rect class="box" x="{x}" y="30" width="{w}" height="158" rx="14"/>')
        if badge:
            pw = 18 + 7.2*len(badge)
            out.append(f'<rect class="pill" x="{x+14}" y="18" width="{pw:.0f}" height="24" rx="12"/>')
            out.append(f'<text class="pill-text" x="{x+14+pw/2:.0f}" y="34.5" text-anchor="middle">{badge}</text>')
        out.append(f'<circle class="num" cx="{x+28}" cy="72" r="13"/><text class="num-text" x="{x+28}" y="77" text-anchor="middle">{i+1}</text>')
        out.append(f'<text class="title plan" x="{x+16}" y="110">{t}</text>')
        out.append(f'<text class="sub" x="{x+16}" y="132">{s}</text>')
        out.append(f'<text class="file" x="{x+16}" y="154">{f}</text>')
        out.append(f'<text class="who" x="{x+16}" y="172">{who}</text>')
        out.append('</g>')
        if i < 3:
            out.append(f'<line class="arrow" x1="{x+w+3}" y1="105" x2="{x+w+15}" y2="105" marker-end="url(#b-{theme})"/>')
        x += w + 19
    out.append('</svg>')
    return '\n'.join(out)

CSS = FONTS + r'''
*{box-sizing:border-box}
body{margin:0;font-family:'IBM Plex Sans',system-ui,sans-serif;background:#eef3f5;color:#00263a}
header{padding:32px 40px 8px;max-width:1500px;margin:auto}
header .eyebrow{color:#e0421f;font-weight:600}
h1{margin:.2em 0 .3em;font-size:30px;color:#00394d}
header p{max-width:900px;line-height:1.55;color:#40565e}
section{max-width:1500px;margin:auto;padding:8px 40px 24px}
h2{font-size:20px;color:#00394d;margin:28px 0 4px}
h2 small{font-weight:400;color:#5f767e;font-size:15px;margin-left:8px}
.row{display:grid;grid-template-columns:1fr 1fr;gap:18px;margin:12px 0}
.page{border-radius:12px;padding:20px 22px 16px;border:1px solid #d6e1e5}
.page .tag{font-size:12px;font-weight:600;letter-spacing:.04em;text-transform:uppercase;margin-bottom:10px}
.page.light{background:#fff;color:#40565e}.page.light .tag{color:#5f767e}
.page.dark{background:#00394d;color:#dce5e8;border-color:#00394d}.page.dark .tag{color:#9cbac4}
.page p{margin:0 0 12px;font-size:14px;line-height:1.5}
figure{margin:0;display:grid;gap:8px}
figure .scroll{border-radius:14px;padding:12px;overflow:hidden}
figure svg{display:block;width:100%;height:auto}
figcaption{font-size:13px}
.light figcaption{color:#4f6670}.dark figcaption{color:#b4c8cf}
text{font-family:'IBM Plex Sans',sans-serif}
.screen .title.plan,.paper.light .title.plan{font-size:15.5px}
.mono{font-family:ui-monospace,Menlo,Consolas,monospace}

/* --- current tokens --- */
.cur.light{--dg-bg:#fff;--dg-box:#f4f8f9;--dg-file:#fff;--dg-ink:#00263a;--dg-muted:#4f6670;--dg-line:#567079;--dg-you:#e0421f;--dg-you-text:#c4361b;--dg-on-you:#1a0a05;--dg-claude:#004c66}
.cur.dark{--dg-bg:#00394d;--dg-box:#0b4a61;--dg-file:#00394d;--dg-ink:#f2f7f8;--dg-muted:#b4c8cf;--dg-line:#a7c6d1;--dg-you:#ff8a70;--dg-you-text:#ffa390;--dg-on-you:#1a0a05;--dg-claude:#7cc8e2}
.cur .scroll{background:var(--dg-bg);border:1px solid rgba(107,133,144,.35)}

/* --- proposal A: the training's screen, in both themes --- */
.screen .scroll{position:relative;padding:22px 16px 14px;
  background:radial-gradient(ellipse 70% 90% at 50% 45%,#0c6280 0%,#004a63 55%,#00303f 100%);
  border:1px solid rgba(255,255,255,.08)}
.screen .scroll::before{content:"";position:absolute;left:0;top:0;height:3px;width:34%;background:#ff5331;border-radius:14px 0 0 0}
.screen.dark .scroll{box-shadow:0 0 0 1px rgba(255,255,255,.10)}
.screen .box{fill:rgba(255,255,255,.055);stroke-width:2}
.screen .you .box{stroke:#ff5331}
.screen .claude .box{stroke:#7cc8e2;stroke-width:1.5}
.screen .kept .box{stroke:#a7c6d1;stroke-dasharray:5 4;stroke-width:1.5}
.screen .pill{fill:#ff5331}
.screen .claude .pill{fill:#7cc8e2}
.screen .kept .pill{fill:#c9dbe1}
.screen .pill-text{font-size:12.5px;font-weight:600;fill:#1a0a05}
.screen .claude .pill-text,.screen .kept .pill-text{fill:#00263a}
.screen .title{font-size:17px;font-weight:700;fill:#fff}
.screen .sub{font-size:13px;fill:#c9dbe1}
.screen .file{font-size:12.5px;font-weight:600;fill:#9fd8ec;font-family:ui-monospace,Menlo,Consolas,monospace}
.screen .who{font-size:12px;fill:#b4c8cf}
.screen .num{fill:#ff5331}.screen .claude .num{fill:#7cc8e2}
.screen .num-text{font-size:13px;font-weight:700;fill:#1a0a05}
.screen .arrow{stroke:#a7c6d1;stroke-width:2}.screen .arrowhead{fill:#a7c6d1}

/* --- proposal B: the training's shapes on the page's own colors --- */
.paper.light .scroll{background:linear-gradient(180deg,#f4f8f9,#ffffff);border:1px solid #dce5e8;position:relative;padding:22px 16px 14px}
.paper.light .scroll::before{content:"";position:absolute;left:0;top:0;height:3px;width:34%;background:#ff5331;border-radius:14px 0 0 0}
.paper.light .box{fill:#fff;stroke-width:2}
.paper.light .you .box{stroke:#e0421f}
.paper.light .claude .box{stroke:#004c66;stroke-width:1.5}
.paper.light .kept .box{stroke:#567079;stroke-dasharray:5 4;stroke-width:1.5}
.paper.light .pill{fill:#ff5331}.paper.light .claude .pill{fill:#004c66}.paper.light .kept .pill{fill:#dce5e8}
.paper.light .pill-text{font-size:12.5px;font-weight:600;fill:#1a0a05}
.paper.light .claude .pill-text{fill:#fff}.paper.light .kept .pill-text{fill:#00263a}
.paper.light .title{font-size:17px;font-weight:700;fill:#00394d}
.paper.light .sub{font-size:13px;fill:#4f6670}
.paper.light .file{font-size:12.5px;font-weight:600;fill:#004c66;font-family:ui-monospace,Menlo,Consolas,monospace}
.paper.light .who{font-size:12px;fill:#4f6670}
.paper.light .num{fill:#ff5331}.paper.light .claude .num{fill:#004c66}
.paper.light .num-text{font-size:13px;font-weight:700;fill:#1a0a05}.paper.light .claude .num-text{fill:#fff}
.paper.light .arrow{stroke:#567079;stroke-width:2}.paper.light .arrowhead{fill:#567079}
.legend{display:flex;gap:18px;flex-wrap:wrap;font-size:14px;color:#40565e;margin:6px 0 0}
.legend b{color:#00394d}
'''

CAP1 = "Les cinq étapes : celles en corail sont les vôtres, celles en bleu sont celles de Claude, et celle en pointillés est conservée pour plus tard. Rien n'est réalisé avant l'étape 3."
CAP2 = "Dans un plan : quatre fichiers courts, du pourquoi aux tâches. Le premier est pour tous ; plus on va à droite, plus c'est technique."
P1 = "Chaque modification suit le même chemin, en cinq étapes."
P2 = "Un plan tient en quatre fichiers, à lire de gauche à droite."

def page(cls, theme, tag, para, svg, cap):
    return f'<div class="page {theme} {cls}"><div class="tag">{tag}</div><p>{para}</p><figure><div class="scroll">{svg}</div><figcaption>{cap}</figcaption></figure></div>'

def block(title, note, cur_svg, mk, para, cap):
    h = f'<h2>{title}<small>{note}</small></h2>'
    h += '<h3 style="margin:18px 0 0;font-size:15px;color:#5f767e">Aujourd\'hui</h3><div class="row">'
    h += page('cur','light','Thème clair',para,cur_svg,cap)+page('cur','dark','Thème sombre',para,cur_svg,cap)+'</div>'
    h += '<h3 style="margin:18px 0 0;font-size:15px;color:#e0421f">Proposition A — « l\'écran de la formation », dans les deux thèmes</h3><div class="row">'
    h += page('screen','light','Thème clair',para,mk('screen'),cap)+page('screen','dark','Thème sombre',para,mk('screen'),cap)+'</div>'
    h += '<h3 style="margin:18px 0 0;font-size:15px;color:#e0421f">Proposition B — les formes de la formation, aux couleurs de la page</h3><div class="row">'
    h += page('paper','light','Thème clair',para,mk('paper'),cap)+page('screen','dark','Thème sombre (identique à A)',para,mk('screen'),cap)+'</div>'
    return h

html = f'''<!DOCTYPE html><html lang="fr"><head><meta charset="utf-8"><title>Maquette — les schémas aux couleurs de la formation</title><style>{CSS}</style></head><body>
<header><div class="eyebrow">Maquette · à valider</div><h1>Les schémas aux couleurs de la formation</h1>
<p>Deux schémas représentatifs, tels qu'ils sont aujourd'hui puis dans deux propositions, en thème clair et en thème sombre. Repris des vidéos : le fond bleu pétrole en dégradé et le filet corail en haut, les titres blancs en gras, les étiquettes en pastille (« 1 · Vous »), le corail pour ce que vous faites et le bleu clair pour Claude. Le sens des couleurs ne change pas ; seul le dessin change. Une fois une proposition choisie, les 21 schémas de chaque édition sont redessinés ainsi.</p>
<div class="legend"><span><b>A</b> : chaque schéma ressemble à un écran des vidéos, même sur une page claire.</span><span><b>B</b> : en thème clair, le schéma reste clair et ne reprend que les formes ; en sombre, il est identique à A.</span></div></header>
<section>
{block('Les cinq étapes','workflow.md, introduction.md', current('docs/fr/src/workflow.md'), steps_svg, P1, CAP1)}
{block("Les quatre fichiers d'un plan",'guides/review-a-plan.md', current('docs/fr/src/guides/review-a-plan.md'), plan_svg, P2, CAP2)}
</section></body></html>'''
OUT.write_text(html)
print(OUT, len(html))
