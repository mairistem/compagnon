# Video training

**Twelve short chapters to master Compagnon, from your first plan to filing it away.**

The training shows Compagnon on a real project, screen by screen: asking
for a plan from a Jira ticket, reading it, correcting it, approving it, then
building it and filing it away. It lasts about 17 minutes in all, in twelve
chapters of one to two minutes; each can be watched on its own, in the order
that suits you. The videos are in French, with French subtitles. Under each
video, a summary in English says what it shows, if you would rather read.

Each page of this documentation that a chapter illustrates links to it with
a "Video" card: you find the right video when you need it.

<figure class="diagram">
<div class="scroll">
<svg viewBox="0 0 760 150" role="img" aria-label="The training in three parts: chapters 0 to 3, getting going; chapters 4 to 8, one change from end to end, ask, plan, approve, build, file away; chapters 9 to 11, going further.">
<g stroke-width="2" class="box">
<g class="neutral"><rect x="4" y="16" width="236" height="118" rx="14" class="box"/></g>
<g class="you"><rect x="262" y="16" width="236" height="118" rx="14" class="box"/></g>
<g class="neutral"><rect x="520" y="16" width="236" height="118" rx="14" class="box"/></g>
</g>
<path d="M243,75h14m-6,-5l6,5l-6,5M501,75h14m-6,-5l6,5l-6,5" fill="none" stroke-width="2" class="arrow"/>
<g class="mono sub" font-size="12"><g class="neutral"><rect class="pill" x="18" y="4" width="128" height="24" rx="12"/><text class="pill-text" x="82" y="20.5" text-anchor="middle">Chapters 0 to 3</text></g><g class="you"><rect class="pill" x="276" y="4" width="128" height="24" rx="12"/><text class="pill-text" x="340" y="20.5" text-anchor="middle">Chapters 4 to 8</text></g><g class="neutral"><rect class="pill" x="534" y="4" width="135" height="24" rx="12"/><text class="pill-text" x="601.5" y="20.5" text-anchor="middle">Chapters 9 to 11</text></g></g>
<g font-size="16" font-weight="600" class="title"><text x="20" y="74">Getting going</text><text x="278" y="74">One change</text><text x="536" y="74">Going further</text></g>
<g font-size="13" class="sub"><text x="20" y="100">Compagnon, Claude Code,</text><text x="20" y="118">installing</text><text x="278" y="100">Ask · Plan · Approve ·</text><text x="278" y="118">Build · File away</text><text x="536" y="100">when it gets stuck,</text><text x="536" y="118">the commands, the pitfalls</text></g>
</svg>
</div>
<figcaption>Chapters 4 to 8 follow one change from end to end, on the same ticket.</figcaption>
</figure>

<div class="example">
<p class="example-title">Example</p>

```text
> Prepare a plan for MP-431.
⏺ I read ticket MP-431, "Dark mode". The plan is ready: why, what, how,
  and the tasks. Nothing is coded before you agree.
> In the plan, keep the theme the user chose by hand.
⏺ Plan updated: 1 requirement added, 1 scenario, 2 tasks added.
> The plan is good, implement it.
⏺ Task 1.1: test passed. Task 1.2: test passed. Task 1.3: test passed.
> The change is done, archive it.
⏺ The requirements join the project's specs; the plan is archived.
```

The training's four requests, on its ticket MP-431; the videos say them in
French, and chapters 4 to 8 each show one on screen.

</div>

## Getting going

### Introduction

<figure class="video" aria-labelledby="video-c0">
<figcaption><span class="video-title" id="video-c0">Introduction</span> · video in French, French subtitles, 1 min 04</figcaption>
<p>Compagnon's promise in one minute, and the outline of the training's eleven chapters.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c0" poster="https://mairistem.github.io/compagnon/videos/compagnon-c0.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c0.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c0.mp4" hreflang="fr">Download the video “Introduction”</a></video>
<p class="video-summary">You have never handed code to an AI; or you have, and ended up with twelve files to review without knowing what it had understood; or you fear losing control. Compagnon answers with a simple order: a plan, your approval, then the code. A mistake is corrected in one sentence, in the plan, rather than in the code. The video ends with the outline of the eleven chapters.</p>
</figure>

### 1. Claude Code in two minutes

<figure class="video" aria-labelledby="video-c1">
<figcaption><span class="video-title" id="video-c1">Claude Code in two minutes</span> · video in French, French subtitles, 1 min 20</figcaption>
<p>What Claude Code is, for those who have never used it.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c1" poster="https://mairistem.github.io/compagnon/videos/compagnon-c1.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c1.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c1.mp4" hreflang="fr">Download the video “Claude Code in two minutes”</a></video>
<p class="video-summary">Claude Code is a programming assistant installed on your computer, in the project's folder. It reads the files, explains them, proposes modifications and runs the tests. You ask in plain words, "Explain what this file does"; it reads the file, explains it, and asks your permission before any modification: yes, yes without asking again, or no. Everything it changes stays in git. It can misunderstand: that is why Compagnon makes it say what it understood before it touches the code.</p>
</figure>

### 2. What is Compagnon?

<figure class="video" aria-labelledby="video-c2">
<figcaption><span class="video-title" id="video-c2">What is Compagnon?</span> · video in French, French subtitles, 1 min 50</figcaption>
<p>What Compagnon adds to Claude Code, and the five steps of a change.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c2" poster="https://mairistem.github.io/compagnon/videos/compagnon-c2.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c2.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c2.mp4" hreflang="fr">Download the video “What is Compagnon?”</a></video>
<p class="video-summary">Compagnon is a way of working for Claude Code, published as open source, that joins the project without replacing Claude Code. It adds a folder holding the project's plans and rules, skills, method sheets Claude follows, and the <code>compagnon</code> command. You keep writing to Claude in your own words; Compagnon sets the order: plan, approval, code. It is installed once per project. The five steps: ask; study and plan; read, correct and approve; build task by task, Claude stopping at the first doubt; file away, the plan kept with the code.</p>
</figure>

### 3. Installing and preparing the project

<figure class="video" aria-labelledby="video-c3">
<figcaption><span class="video-title" id="video-c3">Installing and preparing the project</span> · video in French, French subtitles, 1 min 27</figcaption>
<p>What you need before starting, then the three commands that prepare a project.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c3" poster="https://mairistem.github.io/compagnon/videos/compagnon-c3.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c3.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c3.mp4" hreflang="fr">Download the video “Installing and preparing the project”</a></video>
<p class="video-summary">Before starting: Claude Code installed, the project's folder, Compagnon, installed in one line, and your technical contact for the accesses. In the terminal, <code>compagnon init</code> creates Compagnon's folder, installs the skills and the <code>CLAUDE.md</code> file, then recommends configuring Compagnon. The plans' language is then set to French in <code>config.yaml</code> (<code>language: fr</code>). Last, <code>compagnon doctor</code> lists what is missing, with the fix; having no spec yet is normal right after installing.</p>
</figure>

## One change, from request to filing away

### 4. Asking for a plan from Jira

<figure class="video" aria-labelledby="video-c4">
<figcaption><span class="video-title" id="video-c4">Asking for a plan from Jira</span> · video in French, French subtitles, 2 min 05</figcaption>
<p>A request that names a ticket, and what Claude does with it.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c4" poster="https://mairistem.github.io/compagnon/videos/compagnon-c4.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c4.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c4.mp4" hreflang="fr">Download the video “Asking for a plan from Jira”</a></video>
<p class="video-summary">Once your technical contact has connected Jira, you ask: "Prepare a plan for MP-431." Claude reads the Jira ticket, read-only, studies the code, then creates the change in Compagnon's folder: proposal, specs, design, tasks. It modifies no file of the application, which you check with git. The first line of the proposal cites the ticket. Without a ticket, simply describe the request in your own words.</p>
</figure>

### 5. Reading the plan

<figure class="video" aria-labelledby="video-c5">
<figcaption><span class="video-title" id="video-c5">Reading the plan</span> · video in French, French subtitles, 1 min 54</figcaption>
<p>The plan's four files, who each one is for, and how to spot a missing case.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c5" poster="https://mairistem.github.io/compagnon/videos/compagnon-c5.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c5.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c5.mp4" hreflang="fr">Download the video “Reading the plan”</a></video>
<p class="video-summary">The plan fits in four short files: the proposal says why, for everyone; the specs give the requirements and scenarios, for those who test; the design explains the technical choices, for developers; the tasks list the steps with their test, for Claude. The video reads each one and spots a forgotten case: the user has already chosen a theme by hand. The plan has already been reviewed by a skeptic and experts, inline or each one isolated; but the reviewer who counts is you.</p>
</figure>

### 6. Correcting, then approving

<figure class="video" aria-labelledby="video-c6">
<figcaption><span class="video-title" id="video-c6">Correcting, then approving</span> · video in French, French subtitles, 1 min 06</figcaption>
<p>Having the plan corrected in one sentence, then giving your approval.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c6" poster="https://mairistem.github.io/compagnon/videos/compagnon-c6.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c6.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c6.mp4" hreflang="fr">Download the video “Correcting, then approving”</a></video>
<p class="video-summary">Rather than editing the plan's files by hand, you ask for the correction in one sentence: "In the plan, keep the theme the user chose by hand." Claude updates the proposal, the specs and the tasks, and adds a requirement and a scenario. The oversight is caught before the first line of code. To give your approval: "The plan is good, implement it." As long as the plan is not approved, nothing is built.</p>
</figure>

### 7. Building

<figure class="video" aria-labelledby="video-c7">
<figcaption><span class="video-title" id="video-c7">Building</span> · video in French, French subtitles, 1 min 15</figcaption>
<p>Claude carries out the tasks one by one, and stops at the slightest doubt.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c7" poster="https://mairistem.github.io/compagnon/videos/compagnon-c7.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c7.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c7.mp4" hreflang="fr">Download the video “Building”</a></video>
<p class="video-summary">After your approval, Claude takes the tasks in order and runs each one's test; a box is checked only when its test passes. The <code>/compagnon-apply</code> command exists as a shortcut. You follow the progress in the tasks file. At the slightest doubt, Claude stops and asks you a question, with its options, rather than guessing. At the end, it reviews its own code, runs every test, five tasks out of five, and never files the change away on its own.</p>
</figure>

### 8. Reviewing, testing, filing away

<figure class="video" aria-labelledby="video-c8">
<figcaption><span class="video-title" id="video-c8">Reviewing, testing, filing away</span> · video in French, French subtitles, 1 min 13</figcaption>
<p>What is left to do once Claude is done.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c8" poster="https://mairistem.github.io/compagnon/videos/compagnon-c8.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c8.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c8.mp4" hreflang="fr">Download the video “Reviewing, testing, filing away”</a></video>
<p class="video-summary">First, test as a user would. Then review the code as you would a colleague's: the plan makes this review faster, since you know what the code must do. Then ask for the filing: "The change is done, archive it." The requirements join the project's specs, and the plan is archived and dated; behind every rule, a plan explains why. One gesture is left, and it is yours: the commit.</p>
</figure>

## Going further

### 9. When it gets stuck

<figure class="video" aria-labelledby="video-c9">
<figcaption><span class="video-title" id="video-c9">When it gets stuck</span> · video in French, French subtitles, 1 min 14</figcaption>
<p>Three situations where Claude stops, and what you decide.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c9" poster="https://mairistem.github.io/compagnon/videos/compagnon-c9.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c9.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c9.mp4" hreflang="fr">Download the video “When it gets stuck”</a></video>
<p class="video-summary">A test fails: Claude stops and explains; you decide whether to fix it or go back to the plan. Archiving is refused because a high-severity finding is still open: fixing it, accepting the risk or deferring it is yours to decide. A Compagnon update notice appears: answer "Update now". To stop everything, simply tell Claude. Nothing is filed away or committed without you.</p>
</figure>

### 10. The other commands

<figure class="video" aria-labelledby="video-c10">
<figcaption><span class="video-title" id="video-c10">The other commands</span> · video in French, French subtitles, 1 min 09</figcaption>
<p>Four more skills, which you can also ask for in your own words.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c10" poster="https://mairistem.github.io/compagnon/videos/compagnon-c10.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c10.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c10.mp4" hreflang="fr">Download the video “The other commands”</a></video>
<p class="video-summary"><code>/compagnon-onboard</code>, "Show me Compagnon", introduces a project without modifying anything. <code>/compagnon-explore</code>, "Let's explore…", compares two options without writing anything. <code>/compagnon-configure</code>, "Configure Compagnon for this project", proposes the content of <code>config.yaml</code> and waits for your approval. <code>/compagnon-sync</code>, "Sync the specs", updates the project's specs. The command is optional: speak normally, and if Claude picks the wrong method, name the command.</p>
</figure>

### 11. Pitfalls and cheat sheet

<figure class="video" aria-labelledby="video-c11">
<figcaption><span class="video-title" id="video-c11">Pitfalls and cheat sheet</span> · video in French, French subtitles, 1 min 06</figcaption>
<p>The three pitfalls to avoid, and the four requests to keep at hand.</p>
<video controls preload="none" width="1920" height="1080" aria-labelledby="video-c11" poster="https://mairistem.github.io/compagnon/videos/compagnon-c11.jpg" src="https://mairistem.github.io/compagnon/videos/compagnon-c11.mp4"><a href="https://mairistem.github.io/compagnon/videos/compagnon-c11.mp4" hreflang="fr">Download the video “Pitfalls and cheat sheet”</a></video>
<p class="video-summary">Three pitfalls: approving without having read the specs; editing the plan's files by hand; stopping before the end, without reviewing, filing away and committing. The four requests of the journey: "Prepare a plan for…", "In the plan, change…", "The plan is good, implement it.", "The change is done, archive it.". For a first, risk-free try: "Show me Compagnon", then a plan for a small ticket, stopping at the reading.</p>
</figure>

The one-page cheat sheet holds the four requests, the commands, the
three pitfalls and what to do when it gets stuck: [download it as a
PDF](https://mairistem.github.io/compagnon/videos/compagnon-aide-memoire.pdf)
(in French).

## Next step

[Installation](installation.md)
