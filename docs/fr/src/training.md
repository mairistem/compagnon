# La formation en vidéo

**Douze chapitres courts pour maîtriser Compagnon, du premier plan à son classement.**

La formation montre Compagnon sur un vrai projet, écran par écran :
demander un plan à partir d'un ticket Jira, le lire, le corriger,
l'approuver, puis le réaliser et le classer. Elle dure environ 17 minutes en
tout, en douze chapitres d'une à deux minutes ; chacun se regarde seul, dans
l'ordre qui vous convient. Les vidéos sont en français, sous-titrées. Sous
chaque vidéo, un résumé dit ce qu'elle montre, si vous préférez lire.

Chaque page de la documentation qu'un chapitre illustre y renvoie par une
carte « En vidéo » : vous retrouvez la bonne vidéo au moment où vous en avez
besoin.

<figure class="diagram">
<div class="scroll">
<svg viewBox="0 0 760 150" role="img" aria-label="La formation en trois temps : chapitres 0 à 3, se lancer ; chapitres 4 à 8, une modification de bout en bout, demander, planifier, approuver, réaliser, classer ; chapitres 9 à 11, aller plus loin.">
<g stroke-width="2" class="box">
<g class="neutral"><rect x="4" y="16" width="236" height="118" rx="14" class="box"/></g>
<g class="you"><rect x="262" y="16" width="236" height="118" rx="14" class="box"/></g>
<g class="neutral"><rect x="520" y="16" width="236" height="118" rx="14" class="box"/></g>
</g>
<path d="M243,75h14m-6,-5l6,5l-6,5M501,75h14m-6,-5l6,5l-6,5" fill="none" stroke-width="2" class="arrow"/>
<g class="mono sub" font-size="12"><g class="neutral"><rect class="pill" x="18" y="4" width="128" height="24" rx="12"/><text class="pill-text" x="82" y="20.5" text-anchor="middle">Chapitres 0 à 3</text></g><g class="you"><rect class="pill" x="276" y="4" width="128" height="24" rx="12"/><text class="pill-text" x="340" y="20.5" text-anchor="middle">Chapitres 4 à 8</text></g><g class="neutral"><rect class="pill" x="534" y="4" width="135" height="24" rx="12"/><text class="pill-text" x="601.5" y="20.5" text-anchor="middle">Chapitres 9 à 11</text></g></g>
<g font-size="16" font-weight="600" class="title"><text x="20" y="74">Se lancer</text><text x="278" y="74">Une modification</text><text x="536" y="74">Aller plus loin</text></g>
<g font-size="13" class="sub"><text x="20" y="100">Compagnon, Claude Code,</text><text x="20" y="118">l'installation</text><text x="278" y="100">Demander · Planifier ·</text><text x="278" y="118">Approuver · Réaliser · Classer</text><text x="536" y="100">les blocages, les commandes,</text><text x="536" y="118">les pièges</text></g>
</svg>
</div>
<figcaption>Les chapitres 4 à 8 suivent une modification de bout en bout, sur le même ticket.</figcaption>
</figure>

<div class="example">
<p class="example-title">Exemple</p>

```text
> Prépare un plan pour MP-431.
⏺ J'ai lu le ticket MP-431, « Mode sombre ». Le plan est prêt : pourquoi,
  quoi, comment, et les tâches. Rien n'est codé avant votre accord.
> Dans le plan, garde le thème choisi à la main par l'utilisateur.
⏺ Plan mis à jour : 1 exigence ajoutée, 1 scénario, 2 tâches ajoutées.
> Le plan est bon, implémente-le.
⏺ Tâche 1.1 : test réussi. Tâche 1.2 : test réussi. Tâche 1.3 : test réussi.
> Le changement est terminé, archive-le.
⏺ Les exigences rejoignent les spécifications du projet ; le plan est archivé.
```

Les quatre phrases de la formation, sur son ticket MP-431 : chaque chapitre
de 4 à 8 en montre une à l'écran.

</div>

## Se lancer

### Introduction

<figure class="video" aria-labelledby="video-c0">
<figcaption><span class="video-title" id="video-c0">Introduction</span> · vidéo, 1 min 04</figcaption>
<p>La promesse de Compagnon en une minute, et le sommaire des onze chapitres de la formation.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c0" poster="https://mairistem.github.io/compagnon/videos/compagnon-c0.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c0.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c0.mp4">Télécharger la vidéo « Introduction »</a></video>
<p class="video-summary">Vous n'avez jamais confié de code à une I.A. ; ou vous l'avez fait, et vous vous êtes retrouvé avec douze fichiers à relire sans savoir ce qu'elle avait compris ; ou vous craignez de perdre la main. Compagnon répond par un ordre simple : un plan, votre accord, puis le code. Une erreur se corrige en une phrase, dans le plan, plutôt que dans le code. La vidéo se termine sur le sommaire des onze chapitres.</p>
</figure>

### 1. Claude Code en deux minutes

<figure class="video" aria-labelledby="video-c1">
<figcaption><span class="video-title" id="video-c1">Claude Code en deux minutes</span> · vidéo, 1 min 20</figcaption>
<p>Ce qu'est Claude Code, pour qui ne l'a jamais utilisé.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c1" poster="https://mairistem.github.io/compagnon/videos/compagnon-c1.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c1.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c1.mp4">Télécharger la vidéo « Claude Code en deux minutes »</a></video>
<p class="video-summary">Claude Code est un assistant de programmation installé sur votre poste, dans le dossier du projet. Il lit les fichiers, les explique, propose des modifications et lance les tests. On lui demande en français : « Explique-moi ce que fait ce fichier » ; il lit le fichier, l'explique, et demande votre autorisation avant toute modification : oui, oui sans redemander, ou non. Tout ce qu'il change reste dans git. Il peut mal comprendre : c'est pourquoi Compagnon lui fait dire ce qu'il a compris avant de toucher au code.</p>
</figure>

### 2. Qu'est-ce que Compagnon ?

<figure class="video" aria-labelledby="video-c2">
<figcaption><span class="video-title" id="video-c2">Qu'est-ce que Compagnon ?</span> · vidéo, 1 min 50</figcaption>
<p>Ce que Compagnon ajoute à Claude Code, et les cinq étapes d'une modification.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c2" poster="https://mairistem.github.io/compagnon/videos/compagnon-c2.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c2.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c2.mp4">Télécharger la vidéo « Qu'est-ce que Compagnon ? »</a></video>
<p class="video-summary">Compagnon est une méthode de travail pour Claude Code, publiée en open source, qui s'ajoute au projet sans remplacer Claude Code. Il ajoute un dossier où vivent les plans et les règles du projet, des compétences, fiches de méthode que Claude suit, et la commande <code>compagnon</code>. Vous continuez d'écrire à Claude en français ; Compagnon impose l'ordre : plan, accord, code. Il s'installe une fois par projet. Les cinq étapes : demander ; étudier et planifier ; lire, corriger et approuver ; réaliser tâche par tâche, Claude s'arrêtant au premier doute ; classer, le plan rangé avec le code.</p>
</figure>

### 3. Installer et préparer le projet

<figure class="video" aria-labelledby="video-c3">
<figcaption><span class="video-title" id="video-c3">Installer et préparer le projet</span> · vidéo, 1 min 27</figcaption>
<p>Ce qu'il faut avant de commencer, puis les trois commandes qui préparent un projet.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c3" poster="https://mairistem.github.io/compagnon/videos/compagnon-c3.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c3.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c3.mp4">Télécharger la vidéo « Installer et préparer le projet »</a></video>
<p class="video-summary">Avant de commencer : Claude Code installé, le dossier du projet, Compagnon, qui s'installe en une ligne, et votre référent technique pour les accès. Au terminal, <code>compagnon init</code> crée le dossier de Compagnon, installe les compétences et le fichier <code>CLAUDE.md</code>, puis recommande de configurer Compagnon. On règle ensuite la langue des plans sur le français dans <code>config.yaml</code> (<code>language: fr</code>). Enfin, <code>compagnon doctor</code> liste ce qui manque, avec la correction ; l'absence de spécification est normale juste après l'installation.</p>
</figure>

## Une modification, de la demande au classement

### 4. Demander un plan depuis Jira

<figure class="video" aria-labelledby="video-c4">
<figcaption><span class="video-title" id="video-c4">Demander un plan depuis Jira</span> · vidéo, 2 min 05</figcaption>
<p>Une demande qui nomme un ticket, et ce que Claude en fait.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c4" poster="https://mairistem.github.io/compagnon/videos/compagnon-c4.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c4.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c4.mp4">Télécharger la vidéo « Demander un plan depuis Jira »</a></video>
<p class="video-summary">Une fois la connexion à Jira faite par votre référent technique, on demande : « Prépare un plan pour MP-431. » Claude lit le ticket Jira, en lecture seule, étudie le code, puis crée la modification dans le dossier de Compagnon : proposition, spécifications, conception, tâches. Il ne modifie aucun fichier de l'application, ce que l'on vérifie avec git. La première ligne de la proposition cite le ticket. Sans ticket, décrivez simplement la demande avec vos mots.</p>
</figure>

### 5. Lire le plan

<figure class="video" aria-labelledby="video-c5">
<figcaption><span class="video-title" id="video-c5">Lire le plan</span> · vidéo, 1 min 54</figcaption>
<p>Les quatre fichiers du plan, à qui chacun s'adresse, et comment repérer un cas qui manque.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c5" poster="https://mairistem.github.io/compagnon/videos/compagnon-c5.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c5.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c5.mp4">Télécharger la vidéo « Lire le plan »</a></video>
<p class="video-summary">Le plan tient en quatre fichiers courts : la proposition dit pourquoi, pour tous ; les spécifications donnent les exigences et les scénarios, pour ceux qui testent ; la conception explique les choix techniques, pour les développeurs ; les tâches listent les étapes avec leur test, pour Claude. La vidéo lit chacun et repère un cas oublié : l'utilisateur a déjà choisi son thème à la main. Le plan a déjà été relu par un contradicteur et des experts, en ligne ou chacun isolé ; mais le relecteur qui compte, c'est vous.</p>
</figure>

### 6. Corriger, puis approuver

<figure class="video" aria-labelledby="video-c6">
<figcaption><span class="video-title" id="video-c6">Corriger, puis approuver</span> · vidéo, 1 min 06</figcaption>
<p>Faire corriger le plan en une phrase, puis donner votre accord.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c6" poster="https://mairistem.github.io/compagnon/videos/compagnon-c6.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c6.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c6.mp4">Télécharger la vidéo « Corriger, puis approuver »</a></video>
<p class="video-summary">Plutôt que de modifier les fichiers du plan à la main, on demande la correction en une phrase : « Dans le plan, garde le thème choisi à la main par l'utilisateur. » Claude met à jour la proposition, les spécifications et les tâches, et ajoute une exigence et un scénario. L'oubli est rattrapé avant la première ligne de code. Pour donner votre accord : « Le plan est bon, implémente-le. » Tant que le plan n'est pas approuvé, rien n'est construit.</p>
</figure>

### 7. La réalisation

<figure class="video" aria-labelledby="video-c7">
<figcaption><span class="video-title" id="video-c7">La réalisation</span> · vidéo, 1 min 15</figcaption>
<p>Claude réalise les tâches une à une, et s'arrête au moindre doute.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c7" poster="https://mairistem.github.io/compagnon/videos/compagnon-c7.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c7.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c7.mp4">Télécharger la vidéo « La réalisation »</a></video>
<p class="video-summary">Après votre accord, Claude prend les tâches dans l'ordre et lance le test de chacune ; une case n'est cochée que si son test réussit. La commande <code>/compagnon-apply</code> existe comme raccourci. Vous suivez l'avancement dans le fichier des tâches. Au moindre doute, Claude s'arrête et vous pose une question, avec ses options, plutôt que de deviner. À la fin, il relit son code, lance tous les tests, cinq tâches sur cinq, et ne classe jamais la modification de lui-même.</p>
</figure>

### 8. Relire, tester, classer

<figure class="video" aria-labelledby="video-c8">
<figcaption><span class="video-title" id="video-c8">Relire, tester, classer</span> · vidéo, 1 min 13</figcaption>
<p>Ce qui reste à faire quand Claude a terminé.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c8" poster="https://mairistem.github.io/compagnon/videos/compagnon-c8.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c8.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c8.mp4">Télécharger la vidéo « Relire, tester, classer »</a></video>
<p class="video-summary">Testez d'abord comme un utilisateur. Relisez ensuite le code comme celui d'un collègue : le plan rend cette relecture plus rapide, puisque vous savez ce que le code doit faire. Puis demandez le classement : « Le changement est terminé, archive-le. » Les exigences rejoignent les spécifications du projet, et le plan est archivé et daté ; derrière chaque règle, un plan explique pourquoi. Il reste un geste, et c'est le vôtre : l'enregistrement dans git.</p>
</figure>

## Aller plus loin

### 9. Quand ça coince

<figure class="video" aria-labelledby="video-c9">
<figcaption><span class="video-title" id="video-c9">Quand ça coince</span> · vidéo, 1 min 14</figcaption>
<p>Trois situations où Claude s'arrête, et ce que vous décidez.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c9" poster="https://mairistem.github.io/compagnon/videos/compagnon-c9.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c9.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c9.mp4">Télécharger la vidéo « Quand ça coince »</a></video>
<p class="video-summary">Un test échoue : Claude s'arrête et explique ; vous décidez de corriger ou de revenir au plan. L'archivage est refusé parce qu'un constat de gravité haute reste ouvert : le corriger, accepter le risque ou le reporter, c'est à vous de trancher. Un avis de mise à jour de Compagnon apparaît : répondez « Mettre à jour maintenant ». Pour tout arrêter, dites-le simplement à Claude. Rien n'est classé ni enregistré sans vous.</p>
</figure>

### 10. Les autres commandes

<figure class="video" aria-labelledby="video-c10">
<figcaption><span class="video-title" id="video-c10">Les autres commandes</span> · vidéo, 1 min 09</figcaption>
<p>Quatre compétences de plus, à demander aussi avec vos mots.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c10" poster="https://mairistem.github.io/compagnon/videos/compagnon-c10.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c10.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c10.mp4">Télécharger la vidéo « Les autres commandes »</a></video>
<p class="video-summary"><code>/compagnon-onboard</code>, « Montre-moi Compagnon », fait découvrir un projet sans rien modifier. <code>/compagnon-explore</code>, « Explorons… », compare deux pistes sans rien écrire. <code>/compagnon-configure</code>, « Configure Compagnon pour ce projet », propose le contenu de <code>config.yaml</code> et attend votre accord. <code>/compagnon-sync</code>, « Synchronise les spécifications », met à jour les spécifications du projet. La commande est facultative : parlez normalement, et si Claude se trompe de méthode, nommez la commande.</p>
</figure>

### 11. Les pièges et l'aide-mémoire

<figure class="video" aria-labelledby="video-c11">
<figcaption><span class="video-title" id="video-c11">Les pièges et l'aide-mémoire</span> · vidéo, 1 min 06</figcaption>
<p>Les trois pièges à éviter, et les quatre phrases à garder sous la main.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c11" poster="https://mairistem.github.io/compagnon/videos/compagnon-c11.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c11.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c11.mp4">Télécharger la vidéo « Les pièges et l'aide-mémoire »</a></video>
<p class="video-summary">Trois pièges : approuver sans avoir lu les spécifications ; modifier à la main les fichiers du plan ; s'arrêter avant la fin, sans relire, classer ni enregistrer. Les quatre phrases du parcours : « Prépare un plan pour… », « Dans le plan, change… », « Le plan est bon, implémente-le. », « Le changement est terminé, archive-le. ». Pour un premier essai sans risque : « Montre-moi Compagnon », puis un plan pour un petit ticket, en s'arrêtant à la lecture.</p>
</figure>

L'aide-mémoire d'une page reprend les quatre phrases, les commandes, les
trois pièges et les cas de blocage : [téléchargez-le en
PDF](https://mairistem.github.io/compagnon/videos/compagnon-aide-memoire.pdf).

## Étape suivante

[Installation](installation.md)
