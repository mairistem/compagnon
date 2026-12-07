# Comment ça marche

<div class="skip-step">

[Vous utilisez seulement Compagnon ? Passez à Adopter Compagnon sur un projet existant](guides/existing-project.md)

</div>

Dans un projet Compagnon, chaque modification passe par les cinq mêmes
étapes, dans le même ordre : le [déroulé](glossary.md#déroulé) de
Compagnon. Vous décidez à deux d'entre elles ; Claude travaille aux autres
et s'arrête dès qu'il a besoin de vous.

<figure class="diagram">
<div class="scroll">
<svg viewBox="0 0 760 170" role="img" aria-label="Cinq étapes : vous demandez avec vos mots ; Claude rédige un plan ; vous l'approuvez ou demandez des corrections ; Claude le réalise tâche par tâche ; la modification est classée et le plan reste avec le code.">
<defs><marker id="dg-workflow-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" class="arrowhead"/></marker></defs>
<g class="st you"><rect x="4" y="32" width="132" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="18" y="20" width="76" height="24" rx="12"/><text class="pill-text" x="56" y="36.5" text-anchor="middle">1 · Vous</text><text x="20" y="98" font-size="16" font-weight="600" class="title">Demander</text><text x="20" y="120" font-size="13" class="sub">avec vos mots</text></g>
<line x1="138" y1="91" x2="154" y2="91" stroke-width="2" marker-end="url(#dg-workflow-arrow)" class="arrow"/>
<g class="st claude"><rect x="157" y="32" width="132" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="171" y="20" width="91" height="24" rx="12"/><text class="pill-text" x="216.5" y="36.5" text-anchor="middle">2 · Claude</text><text x="173" y="98" font-size="16" font-weight="600" class="title">Planifier</text><text x="173" y="120" font-size="13" class="sub">pourquoi, quoi,</text><text x="173" y="137" font-size="13" class="sub">comment, tâches</text></g>
<line x1="291" y1="91" x2="307" y2="91" stroke-width="2" marker-end="url(#dg-workflow-arrow)" class="arrow"/>
<g class="st you"><rect x="310" y="32" width="132" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="324" y="20" width="76" height="24" rx="12"/><text class="pill-text" x="362" y="36.5" text-anchor="middle">3 · Vous</text><text x="326" y="98" font-size="16" font-weight="600" class="title">Approuver</text><text x="326" y="120" font-size="13" class="sub">ou demander des</text><text x="326" y="137" font-size="13" class="sub">corrections</text></g>
<line x1="444" y1="91" x2="460" y2="91" stroke-width="2" marker-end="url(#dg-workflow-arrow)" class="arrow"/>
<g class="st claude"><rect x="463" y="32" width="132" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="477" y="20" width="91" height="24" rx="12"/><text class="pill-text" x="522.5" y="36.5" text-anchor="middle">4 · Claude</text><text x="479" y="98" font-size="16" font-weight="600" class="title">Réaliser</text><text x="479" y="120" font-size="13" class="sub">tâche par tâche,</text><text x="479" y="137" font-size="13" class="sub">testé</text></g>
<line x1="597" y1="91" x2="613" y2="91" stroke-width="2" marker-end="url(#dg-workflow-arrow)" class="arrow"/>
<g class="st kept"><rect x="616" y="32" width="140" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="630" y="20" width="106" height="24" rx="12"/><text class="pill-text" x="683" y="36.5" text-anchor="middle">5 · Conservé</text><text x="632" y="98" font-size="16" font-weight="600" class="title">Classer</text><text x="632" y="120" font-size="13" class="sub">le plan reste</text><text x="632" y="137" font-size="13" class="sub">avec le code</text></g>
</svg>
</div>
<figcaption>Les cinq étapes : celles en corail sont les vôtres, celles en bleu sont celles de Claude, et celle en pointillés est conservée pour plus tard. Rien n'est réalisé avant l'étape 3.</figcaption>
</figure>

<div class="diagram-steps">
<details><summary>1. Vous demandez</summary>

Dites ce que vous voulez avec vos mots : « ajoute un mode sombre », ou
« Prépare un plan pour PROJ-123 ». Claude choisit la compétence qui
correspond.
Pour aller plus loin : [Parler à Claude](skills.md).

</details>
<details><summary>2. Claude planifie</summary>

Claude étudie le code, puis rédige quatre fichiers courts : pourquoi,
quoi, comment et les tâches. Il remet son propre plan en question avant de
vous le montrer.
Pour aller plus loin : [Un exemple de plan commenté](guides/example-plan.md).

</details>
<details><summary>3. Vous approuvez</summary>

Vous lisez le plan, demandez des corrections, puis l'approuvez. Vous
pouvez le faire dans la conversation ou sur GitHub.
Pour aller plus loin : [Relire un plan](guides/review-a-plan.md).

</details>
<details><summary>4. Claude réalise</summary>

Claude réalise les tâches dans l'ordre et lance le test de chacune. Il
s'arrête au premier doute au lieu de deviner.
Pour aller plus loin : [Rôles](roles.md).

</details>
<details><summary>5. Classé</summary>

Les changements du plan rejoignent les spécifications du projet, et le
plan est archivé. La personne suivante sait pourquoi le code est ainsi.
Pour aller plus loin : [Concepts](concepts.md).

</details>
</div>

<details class="video-card">
<summary>En vidéo : Qu'est-ce que Compagnon ? · 1 min 50</summary>

Chapitre 2 sur 11 de la formation Compagnon. Comme chaque chapitre, il se termine par un exercice à faire vous-même et par ce qu'il faut retenir.

<video controls preload="none" width="1920" height="1080" aria-label="Qu'est-ce que Compagnon ?" poster="https://mairistem.github.io/compagnon/videos/compagnon-c2.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c2.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c2.mp4">Télécharger la vidéo « Qu'est-ce que Compagnon ? »</a></video>

[Qu'est-ce que Compagnon ? : le résumé et toute la formation](training.md#2-quest-ce-que-compagnon-)

</details>

À chaque étape, Claude suit une compétence (voir
[Parler à Claude](skills.md)). Cette page dit ce que font les quatre
principales : proposer, réaliser, synchroniser et archiver.

## Les fichiers du plan

Une modification vit dans son propre dossier, `_compagnon/changes/<name>/`.
Chaque fichier qu'il contient est un [artefact](glossary.md#artefact), et
chacun a un seul auteur :

| Fichier | Ce qu'il dit | Qui l'écrit |
|---|---|---|
| `proposal.md` | Pourquoi la modification est nécessaire, ce qui change, quelles [capacités](glossary.md#capacité) (domaines du produit) elle touche, et une note de version pour les utilisateurs | Claude en responsable produit |
| `specs/<capability>/spec.md` | Les [deltas](glossary.md#delta) : le comportement ajouté, modifié, supprimé ou renommé, chacun avec ses scénarios | Claude en analyste qualité |
| `design.md` | Comment ce sera construit : décisions, solutions écartées, risques | Claude en architecte |
| `tasks.md` | La liste des tâches, chacune avec sa vérification | Claude en référent technique ; `/compagnon-apply` coche les cases |
| `review.md` | Le [compte rendu de relecture](guides/review-record.md) : chaque constat, la réponse de l'auteur, la vérification du relecteur | Les rôles relecteurs de Claude, pendant la planification et la réalisation |
| `corrections.md` | Ce sur quoi vous avez corrigé Claude, pour la modification suivante | Claude, quand vous le corrigez ([Les corrections de l'auteur](skills.md#les-corrections-de-lauteur)) |
| `change.yaml` | Les réglages de la modification, comme `skip_specs` | Compagnon le crée ; vous le modifiez |

Le [schéma](glossary.md#schéma) fixe les fichiers que contient un plan ;
celui par défaut, `spec-driven`, demande les quatre premiers. Les
spécifications et la conception demandent d'abord la proposition ; les
tâches demandent les deux. Vous approuvez un plan en lisant la
proposition ; les autres fichiers sont là quand vous voulez le détail.

<details>
<summary>Sous le capot : comment `compagnon status` présente chaque fichier</summary>

`compagnon status` présente chaque artefact comme terminé (`[x]`), prêt à
être rédigé (`[ ]`), bloqué par une dépendance (`[-]`) ou ignoré (`[~]`). Cet
état se déduit uniquement des fichiers présents : Compagnon ne tient aucun
fichier d'état.

</details>

## Proposer

`/compagnon-propose` transforme votre demande en plan complet, et rien de
plus : même si vous dites « construis » ou « corrige », la compétence
s'arrête une fois le plan rédigé et attend votre retour.

<figure class="diagram">
<div class="scroll">
<svg viewBox="0 0 760 170" role="img" aria-label="Comment se construit un plan, en six étapes : Claude comprend la demande et lit le ticket ; enquête sur ce que fait déjà le code ; rédige les quatre fichiers, un rôle chacun ; vérifie que les fichiers concordent ; remet le plan en question avec un contradicteur et des experts ; puis vous l'approuvez.">
<defs><marker id="dg-workflow-plan-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" class="arrowhead"/></marker></defs>
<g class="st claude"><rect x="4" y="32" width="110" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="18" y="20" width="91" height="24" rx="12"/><text class="pill-text" x="63.5" y="36.5" text-anchor="middle">1 · Claude</text><text x="16" y="96" font-size="15" font-weight="600" class="title">Comprendre</text><text x="16" y="117" font-size="12" class="sub">la demande,</text><text x="16" y="133" font-size="12" class="sub">le ticket</text></g>
<line x1="116" y1="91" x2="128" y2="91" stroke-width="2" marker-end="url(#dg-workflow-plan-arrow)" class="arrow"/>
<g class="st claude"><rect x="130" y="32" width="110" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="144" y="20" width="91" height="24" rx="12"/><text class="pill-text" x="189.5" y="36.5" text-anchor="middle">2 · Claude</text><text x="142" y="96" font-size="15" font-weight="600" class="title">Enquêter</text><text x="142" y="117" font-size="12" class="sub">ce que fait déjà</text><text x="142" y="133" font-size="12" class="sub">le code</text></g>
<line x1="242" y1="91" x2="254" y2="91" stroke-width="2" marker-end="url(#dg-workflow-plan-arrow)" class="arrow"/>
<g class="st claude"><rect x="256" y="32" width="110" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="270" y="20" width="91" height="24" rx="12"/><text class="pill-text" x="315.5" y="36.5" text-anchor="middle">3 · Claude</text><text x="268" y="96" font-size="15" font-weight="600" class="title">Rédiger</text><text x="268" y="117" font-size="12" class="sub">quatre fichiers,</text><text x="268" y="133" font-size="12" class="sub">un rôle chacun</text></g>
<line x1="368" y1="91" x2="380" y2="91" stroke-width="2" marker-end="url(#dg-workflow-plan-arrow)" class="arrow"/>
<g class="st claude"><rect x="382" y="32" width="110" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="396" y="20" width="91" height="24" rx="12"/><text class="pill-text" x="441.5" y="36.5" text-anchor="middle">4 · Claude</text><text x="394" y="96" font-size="15" font-weight="600" class="title">Tracer</text><text x="394" y="117" font-size="12" class="sub">les fichiers</text><text x="394" y="133" font-size="12" class="sub">concordent-ils ?</text></g>
<line x1="494" y1="91" x2="506" y2="91" stroke-width="2" marker-end="url(#dg-workflow-plan-arrow)" class="arrow"/>
<g class="st claude"><rect x="508" y="32" width="110" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="522" y="20" width="91" height="24" rx="12"/><text class="pill-text" x="567.5" y="36.5" text-anchor="middle">5 · Claude</text><text x="520" y="96" font-size="15" font-weight="600" class="title">Contester</text><text x="520" y="117" font-size="12" class="sub">contradicteur et</text><text x="520" y="133" font-size="12" class="sub">experts relisent</text></g>
<line x1="620" y1="91" x2="632" y2="91" stroke-width="2" marker-end="url(#dg-workflow-plan-arrow)" class="arrow"/>
<g class="st you"><rect x="634" y="32" width="122" height="118" rx="14" stroke-width="2" class="box"/><rect class="pill" x="648" y="20" width="76" height="24" rx="12"/><text class="pill-text" x="686" y="36.5" text-anchor="middle">6 · Vous</text><text x="646" y="96" font-size="13.5" font-weight="600" class="title">Vous approuvez</text><text x="646" y="117" font-size="12" class="sub">ou demandez des</text><text x="646" y="133" font-size="12" class="sub">corrections</text></g>
</svg>
</div>
<figcaption>Comment se construit un plan : Claude franchit seul cinq étapes, et vérifie deux fois son plan, avant que vous le voyiez.</figcaption>
</figure>

1. **Comprendre.** Claude s'assure de ce qu'il faut construire. Si votre
   demande cite un ticket, comme `PROJ-123`, et que Jira est connecté,
   Claude lit ce ticket une fois, sans le modifier, et le cite en tête de
   la proposition. Voir [Partir d'un ticket Jira](guides/mcp.md).
2. **Enquêter.** Avant d'écrire, Claude lit le code, les tests et la
   documentation que concerne votre demande, et fonde le périmètre dessus.
   Si votre demande contredit les spécifications du projet, il vous le dit
   au lieu de trancher seul.
3. **Rédiger.** Claude rédige les quatre fichiers, chacun dans le rôle
   que donne le tableau ci-dessus, dans
   [la langue que votre projet utilise pour les plans](guides/artifact-language.md).
   Il modifie les exigences existantes que touche la modification au lieu
   d'en ajouter de nouvelles à côté. La conception respecte les
   [décisions](concepts.md#décision) en vigueur, ou propose ouvertement
   d'en remplacer une.
4. **Tracer.** Claude vérifie que rien ne manque entre les fichiers :
   chaque exigence a ses scénarios, chaque scénario une tâche avec un test
   automatisé, et la note de version concorde avec le plan. Les manques
   sont corrigés dans le plan.
5. **Contester.** Claude relit le plan comme le ferait un relecteur
   sceptique : est-ce utile, le périmètre est-il juste, les décisions
   tiennent-elles ? Des experts se joignent à lui pour les points sensibles
   que le plan touche, comme la sécurité ou l'accessibilité (chacun est un
   [domaine](glossary.md#domaine)). Chaque constat va dans le compte rendu
   de relecture ; l'auteur le corrige ou le conteste, et le relecteur
   vérifie chaque réponse une fois. Cette relecture n'élargit jamais le
   périmètre.
6. **Vous approuvez.** Le résumé se termine par au plus cinq **points à
   discuter**, les plus graves d'abord, puis ce que **vous seul pouvez
   décider**. Commencez votre propre relecture par là.

Quel rôle travaille à chaque étape, et ce qu'il vérifie : voir
[Rôles](roles.md).

Certaines modifications ne changent aucun comportement : un nettoyage,
une mise à niveau, de la documentation. Une telle modification déclare
`skip_specs: true` dans son `change.yaml`, et son plan n'a pas de
spécifications.

<details>
<summary>Sous le capot : les commandes que lance la compétence de proposition</summary>

La création du dossier lance `compagnon new change <name>`. Puis, pour
chaque artefact prêt :

```bash
compagnon instructions <artifact> --change <name> --json
```

Le rôle de chaque artefact est déclaré par le schéma et renvoyé par
`compagnon instructions`. À chaque étape, la compétence demande
`compagnon roles --at <step>` les rôles de l'étape et applique leurs
critères, y compris les critères ajoutés par votre projet ; une étape dont
votre configuration désactive le rôle est sautée, et le résumé le signale
(voir [Configurer les rôles](roles.md#configurer-les-rôles)). Votre demande
n'autorise que la planification : la compétence n'écrit rien hors du
dossier de la modification.

Une fois la proposition écrite, Compagnon donne à la compétence les
exigences existantes que la modification touche probablement. Cette liste
est un point de départ : il peut en manquer.

</details>

<details>
<summary>Sous le capot : les deux relectures en détail</summary>

1. **Traçabilité** — chaque capacité a son fichier de spécification, chaque exigence
   un scénario nominal et un scénario d'erreur ou de cas limite, chaque
   scénario une tâche dont la vérification le couvre par un test
   automatisé, une tâche met à jour la documentation lorsque la section
   Impact touche un comportement documenté, et la
   [note de version](reference/file-formats.md#release-note) de la proposition
   concorde avec le plan — chaque élément incompatible de What Changes, et
   chaque exigence supprimée ou modifiée de façon incompatible, a son élément
   **BREAKING**. Les manques sont corrigés dans les artefacts.
2. **Relecture contradictoire** — la compétence relit le plan en relecteur
   sceptique : besoin, périmètre, spécifications, décisions, hypothèses, tâches,
   et si `## Domains` coche chaque domaine que le plan touche, ainsi que
   les [`rules`](reference/configuration.md#rules) de votre projet. Le
   contradicteur ne relit lui-même aucun domaine : sécurité, données
   personnelles, migration, exploitation, performance et accessibilité
   reviennent à leurs experts. Les
   [experts](roles.md#experts-et-domaines) dont la proposition coche le
   domaine dans `## Domains` rejoignent cette relecture avec leurs propres
   connaissances. Avant d'écrire `## Domains`, la compétence lit les
   [domaines que suggère le diff de la modification](roles.md#les-déclencheurs-et-les-domaines-suggérés)
   et coche chacun ou le garde non coché avec une raison ; le contradicteur
   consigne un constat pour chacun resté `unticked`. Chaque constat est écrit
   dans le [compte rendu de relecture](guides/review-record.md), avec sa
   gravité et sa preuve citée. En
   [mode isolé](roles.md#relecture-en-ligne-ou-isolée), le contrôleur de
   traçabilité et chaque relecteur travaillent comme des sous-agents
   distincts qui ne voient jamais la conversation, et la compétence
   fusionne leurs constats avant de les consigner.

Chaque point à discuter dit quel est le problème, pourquoi il compte, quel
fichier il concerne, quel rôle l'a relevé, et l'identifiant et le statut
du constat. S'il n'y en a aucun, le résumé le dit.

</details>

## Les autres compétences

- `/compagnon-explore` mûrit une idée avec vous et n'écrit rien.
- `/compagnon-update` révise un fichier d'un plan, vous signale les
  répercussions sur les autres, et se termine par `compagnon validate`.
  Elle ne touche pas au code.
- `/compagnon-onboard` fait visiter, liste jusqu'à cinq éléments
  d'installation manquants signalés par `compagnon doctor`, et propose une
  prochaine action. Elle ne modifie rien.
- `/compagnon-configure` lit votre projet et propose le `context:` et les
  `rules:` de `_compagnon/config.yaml`, règles de test comprises, et
  n'écrit qu'après votre accord. `compagnon init` et `compagnon status` la
  recommandent tant qu'il n'y a aucune `rules:`.

Leurs postures sont décrites dans [Rôles](roles.md).

## Pour aller plus loin

- [Parler à Claude](skills.md) : comment solliciter chaque compétence.
- [Relire un plan](guides/review-a-plan.md) : ce qu'on vérifie dans chaque
  fichier.
- [Rôles](roles.md) : les critères de chaque rôle, à chaque étape.
- [Compte rendu de relecture](guides/review-record.md) : la vie d'un
  constat.
- [Interface en ligne de commande](reference/cli.md) : chaque commande et
  chaque option.

## Étape suivante

[Concepts](concepts.md)
