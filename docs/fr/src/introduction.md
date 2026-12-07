# Compagnon en deux minutes

**Planifiez avec Claude avant qu'il ne code.**

Compagnon vous aide à travailler avec Claude Code, l'assistant de
programmation d'Anthropic, sans perdre la main. Avant d'écrire du code,
Claude rédige un plan court que vous pouvez lire et corriger. Une fois que
vous êtes d'accord, Claude construit exactement cela, et le plan reste dans
votre [dépôt](glossary.md#dépôt) (le dossier qui contient les fichiers du
projet) comme trace de ce qui a été fait, et pourquoi.

Inutile de savoir comment fonctionne l'IA. Vous demandez avec vos mots —
« ajoute un mode sombre qui suit le réglage du système » — et Compagnon
guide Claude pour le reste. Votre travail est dans Jira ? Dites « Prépare
un plan pour PROJ-123 » : Claude lit le ticket, sans le modifier, et le
cite en tête du plan ([Partir d'un ticket Jira](guides/mcp.md)).

<div class="example">
<p class="example-title">Exemple</p>

```text
> Ajoute un mode sombre qui suit le réglage du système
⏺ J'écris d'abord un plan : pourquoi, ce qui change, comment, et les tâches.
⏺ Le plan est prêt dans _compagnon/changes/mode-sombre/. Lisez d'abord
  proposal.md ; rien n'est construit avant votre accord.
> Le plan est bon, implémente-le
⏺ 7 tâches sur 7 faites, chacune testée.
```

Vous avez demandé avec vos mots ; Claude a planifié, attendu, puis construit.

</div>

<details class="video-card">
<summary>En vidéo : Introduction · 1 min 04</summary>

L'introduction de la formation Compagnon : elle présente ses onze chapitres.

<video controls preload="none" width="1920" height="1080" aria-label="Introduction" poster="https://mairistem.github.io/compagnon/videos/compagnon-c0.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c0.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c0.mp4">Télécharger la vidéo « Introduction »</a></video>

[Introduction : le résumé et toute la formation](training.md#introduction)

</details>

## Qui décide

Vous. Claude propose, vous décidez, et rien n'est construit avant votre
accord :

<figure class="diagram">
<div class="scroll">
<svg viewBox="0 0 760 150" role="img" aria-label="Cinq étapes : vous demandez, Claude planifie, vous approuvez, Claude réalise, la modification est classée.">
<g stroke-width="2" class="box">
<g class="you"><rect x="4" y="16" width="132" height="118" rx="14" class="box"/><rect x="310" y="16" width="132" height="118" rx="14" class="box"/></g>
<g class="claude"><rect x="157" y="16" width="132" height="118" rx="14" class="box"/><rect x="463" y="16" width="132" height="118" rx="14" class="box"/></g>
<g class="kept"><rect x="616" y="16" width="140" height="118" rx="14" class="box"/></g>
</g>
<path d="M139,75h14m-6,-5l6,5l-6,5M292,75h14m-6,-5l6,5l-6,5M445,75h14m-6,-5l6,5l-6,5M598,75h14m-6,-5l6,5l-6,5" fill="none" stroke-width="2" class="arrow"/>
<g class="mono sub" font-size="12">
<g class="you"><rect class="pill" x="18" y="4" width="76" height="24" rx="12"/><text class="pill-text" x="56" y="20.5" text-anchor="middle">1 · Vous</text></g><g class="claude"><rect class="pill" x="171" y="4" width="91" height="24" rx="12"/><text class="pill-text" x="216.5" y="20.5" text-anchor="middle">2 · Claude</text></g><g class="you"><rect class="pill" x="324" y="4" width="76" height="24" rx="12"/><text class="pill-text" x="362" y="20.5" text-anchor="middle">3 · Vous</text></g><g class="claude"><rect class="pill" x="477" y="4" width="91" height="24" rx="12"/><text class="pill-text" x="522.5" y="20.5" text-anchor="middle">4 · Claude</text></g><g class="kept"><rect class="pill" x="630" y="4" width="106" height="24" rx="12"/><text class="pill-text" x="683" y="20.5" text-anchor="middle">5 · Conservé</text></g>
</g>
<g font-size="16" font-weight="600" class="title">
<text x="20" y="78">Demander</text><text x="173" y="78">Planifier</text><text x="326" y="78">Approuver</text><text x="479" y="78">Réaliser</text><text x="632" y="78">Classer</text>
</g>
<g font-size="13" class="sub">
<text x="20" y="104">avec vos mots</text><text x="173" y="104">pourquoi,</text><text x="173" y="121">comment, tâches</text><text x="326" y="104">ou le corriger</text><text x="479" y="104">tâche par tâche</text><text x="632" y="104">avec le code</text>
</g>
</svg>
</div>
<figcaption>Les étapes en corail sont les vôtres, celles en bleu sont à Claude ; le plan est conservé avec le code.</figcaption>
</figure>

Chaque décision est consignée là où toute votre équipe peut la lire.

## Le nom

Compagnon vient du compagnonnage, la tradition des métiers d'art : un
maître mène l'ouvrage, les compagnons le réalisent, et chacun suit des plans
arrêtés à l'avance. Ici, vous êtes le maître, et les [agents](glossary.md#agent) de Claude
sont vos compagnons.

## Ce que vous y gagnez

- **Moins de surprises.** Vous voyez ce que Claude va faire avant qu'il le
  fasse.
- **Une mémoire partagée.** Les plans et les décisions restent dans le
  dépôt, en texte simple : chacun peut comprendre plus tard pourquoi une
  chose a été construite.
- **Des décisions qui tiennent.** Une fois qu'un choix est tranché par votre
  équipe, Claude le suit au lieu de le remettre en cause à chaque
  modification.

## Par où commencer

La documentation se lit comme un parcours en cinq étapes. Les étapes 1 à 3
suffisent pour travailler au quotidien ; les étapes 4 et 5 sont pour qui
veut aller plus loin. Chaque page se termine par « Étape suivante » ; une
page dont certains lecteurs n'ont pas besoin s'ouvre sur un bouton qui dit
qui peut la passer.

<figure class="diagram">
<div class="scroll">
<svg viewBox="0 0 760 190" role="img" aria-label="Le parcours de lecture en cinq étapes : 1, Découvrir, deux pages ; 2, Démarrer, deux pages ; 3, Au quotidien, cinq pages ; 4, Comprendre, cinq pages ; 5, Pour l'équipe, six pages. Les étapes 1 à 3 sont pour tous, les étapes 4 et 5 pour aller plus loin. Les annexes se lisent au besoin.">
<g stroke-width="2" class="box">
<g class="you"><rect x="4" y="40" width="136" height="96" rx="14" class="box"/></g>
<g class="you"><rect x="158" y="40" width="136" height="96" rx="14" class="box"/></g>
<g class="you"><rect x="312" y="40" width="136" height="96" rx="14" class="box"/></g>
<g class="claude"><rect x="466" y="40" width="136" height="96" rx="14" class="box"/></g>
<g class="claude"><rect x="620" y="40" width="136" height="96" rx="14" class="box"/></g>
</g>
<path d="M142,88h12m-6,-5l6,5l-6,5M296,88h12m-6,-5l6,5l-6,5M450,88h12m-6,-5l6,5l-6,5M604,88h12m-6,-5l6,5l-6,5" fill="none" stroke-width="2" class="arrow"/>
<g class="mono sub" font-size="12">
<g class="you"><rect class="pill" x="4" y="7.5" width="84" height="24" rx="12"/><text class="pill-text" x="46" y="24" text-anchor="middle">Pour tous</text></g><g class="claude"><rect class="pill" x="466" y="7.5" width="164" height="24" rx="12"/><text class="pill-text" x="548" y="24" text-anchor="middle">Pour aller plus loin</text></g>
</g>
<path d="M4,30H446M466,30H756" fill="none" stroke-width="2" class="arrow"/>
<g class="you"><circle cx="30" cy="66" r="12" class="num"/></g><g class="you"><text x="30" y="71" text-anchor="middle" font-size="13" font-weight="600" class="num-text">1</text></g>
<text x="18" y="104" font-size="15" font-weight="600" class="title">Découvrir</text>
<text x="18" y="124" font-size="13" class="sub">2 pages</text>
<g class="you"><circle cx="184" cy="66" r="12" class="num"/></g><g class="you"><text x="184" y="71" text-anchor="middle" font-size="13" font-weight="600" class="num-text">2</text></g>
<text x="172" y="104" font-size="15" font-weight="600" class="title">Démarrer</text>
<text x="172" y="124" font-size="13" class="sub">2 pages</text>
<g class="you"><circle cx="338" cy="66" r="12" class="num"/></g><g class="you"><text x="338" y="71" text-anchor="middle" font-size="13" font-weight="600" class="num-text">3</text></g>
<text x="326" y="104" font-size="15" font-weight="600" class="title">Au quotidien</text>
<text x="326" y="124" font-size="13" class="sub">5 pages</text>
<g class="claude"><circle cx="492" cy="66" r="12" class="num"/></g><g class="claude"><text x="492" y="71" text-anchor="middle" font-size="13" font-weight="600" class="num-text">4</text></g>
<text x="480" y="104" font-size="15" font-weight="600" class="title">Comprendre</text>
<text x="480" y="124" font-size="13" class="sub">5 pages</text>
<g class="claude"><circle cx="646" cy="66" r="12" class="num"/></g><g class="claude"><text x="646" y="71" text-anchor="middle" font-size="13" font-weight="600" class="num-text">5</text></g>
<text x="634" y="104" font-size="15" font-weight="600" class="title">Pour l'équipe</text>
<text x="634" y="124" font-size="13" class="sub">6 pages</text>
<g class="kept"><rect x="4" y="150" width="752" height="34" rx="10" fill="none" stroke-width="1.5" class="box"/></g>
<text x="20" y="172" font-size="13" class="sub">Annexes : référence, glossaire, FAQ, un exemple de plan — à ouvrir au besoin.</text>
</svg>
</div>
<figcaption>Lisez les étapes dans l'ordre ; les étapes 1 à 3 suffisent au quotidien, les étapes 4 et 5 vont plus loin.</figcaption>
</figure>

Chaque terme est expliqué, en mots simples, dans le [Glossaire](glossary.md).

D'où vient Compagnon, et pourquoi : [Origines](origins.md).

## Étape suivante

[La formation en vidéo](training.md)
