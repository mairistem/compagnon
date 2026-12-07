# Approving a plan on GitHub

This page is for you if your team works on GitHub and you are
asked to approve a plan, without Claude Code and without a
[terminal](../glossary.md#terminal). Everything happens in your web
browser, on the site your team already uses.

Read [Reviewing a plan](review-a-plan.md) first: it says what to check in
each part of a plan. [An annotated example plan](example-plan.md) shows a
complete one.

<figure class="diagram">
<div class="scroll">
<svg viewBox="0 -8 760 238" role="img" aria-label="Approving on GitHub, the pull request's timeline in five steps: 1, the plan is pushed in a pull request; 2, you comment on its lines, and Claude updates the plan until it suits you; 3, you approve the request; 4, Claude builds exactly what the plan says; 5, the team reviews the code.">
<defs><marker id="dg-approve-a-plan-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" class="arrowhead"/></marker></defs>
<g class="neutral"><rect x="4" y="6" width="752" height="218" rx="14" stroke-width="1.5" class="box"/></g>
<g class="you"><path d="M226,102 C222,58 80,58 77,98" stroke-width="2" stroke-dasharray="5 4" marker-end="url(#dg-approve-a-plan-arrow)" class="arrow"/></g>
<text x="152" y="58" text-anchor="middle" font-size="12" class="sub">Claude updates the plan</text>
<line x1="96" y1="120" x2="206" y2="120" stroke-width="2" marker-end="url(#dg-approve-a-plan-arrow)" class="arrow"/>
<line x1="248" y1="120" x2="358" y2="120" stroke-width="2" marker-end="url(#dg-approve-a-plan-arrow)" class="arrow"/>
<line x1="400" y1="120" x2="510" y2="120" stroke-width="2" marker-end="url(#dg-approve-a-plan-arrow)" class="arrow"/>
<line x1="552" y1="120" x2="662" y2="120" stroke-width="2" marker-end="url(#dg-approve-a-plan-arrow)" class="arrow"/>
<g class="claude"><circle cx="76" cy="120" r="16" class="num"/></g>
<g class="claude"><text x="76" y="125" text-anchor="middle" font-size="14" font-weight="600" class="num-text">1</text></g>
<text x="76" y="162" text-anchor="middle" font-size="15" font-weight="600" class="title">Plan pushed</text>
<text x="76" y="184" text-anchor="middle" font-size="12" class="sub">the developer sends</text>
<text x="76" y="201" text-anchor="middle" font-size="12" class="sub">Claude's plan</text>
<g class="you"><circle cx="228" cy="120" r="16" class="num"/></g>
<g class="you"><text x="228" y="125" text-anchor="middle" font-size="14" font-weight="600" class="num-text">2</text></g>
<text x="228" y="162" text-anchor="middle" font-size="15" font-weight="600" class="title">Comments</text>
<text x="228" y="184" text-anchor="middle" font-size="12" class="sub">you comment on</text>
<text x="228" y="201" text-anchor="middle" font-size="12" class="sub">the plan's lines</text>
<g class="you"><circle cx="380" cy="120" r="16" class="num"/></g>
<g class="you"><text x="380" y="125" text-anchor="middle" font-size="14" font-weight="600" class="num-text">3</text></g>
<text x="380" y="162" text-anchor="middle" font-size="15" font-weight="600" class="title">Approval</text>
<text x="380" y="184" text-anchor="middle" font-size="12" class="sub">you approve</text>
<text x="380" y="201" text-anchor="middle" font-size="12" class="sub">the request</text>
<g class="claude"><circle cx="532" cy="120" r="16" class="num"/></g>
<g class="claude"><text x="532" y="125" text-anchor="middle" font-size="14" font-weight="600" class="num-text">4</text></g>
<text x="532" y="162" text-anchor="middle" font-size="15" font-weight="600" class="title">Claude builds</text>
<text x="532" y="184" text-anchor="middle" font-size="12" class="sub">exactly what</text>
<text x="532" y="201" text-anchor="middle" font-size="12" class="sub">the plan says</text>
<g class="neutral"><circle cx="684" cy="120" r="16" stroke-width="2" class="box"/></g>
<text x="684" y="125" text-anchor="middle" font-size="14" font-weight="600" class="title">5</text>
<text x="684" y="162" text-anchor="middle" font-size="15" font-weight="600" class="title">Code reviewed</text>
<text x="684" y="184" text-anchor="middle" font-size="12" class="sub">the team reviews</text>
<text x="684" y="201" text-anchor="middle" font-size="12" class="sub">the code, then merges</text>
<g class="neutral"><rect class="pill" x="18" y="-6" width="179" height="24" rx="12"/><text class="pill-text" x="107.5" y="10.5" text-anchor="middle">Pull request on GitHub</text></g>
</svg>
</div>
<figcaption>Approving on GitHub: the plan arrives as a pull request, you comment until it suits you, you approve, and only then does Claude build the code that the team reviews.</figcaption>
</figure>

## Where the plan arrives

When a developer has had Claude write a plan, they send it to the team as
a request to add it to the project: a
[pull request](../glossary.md#pull-request) on GitHub. You usually receive a notification or an email with its link.

The plan is among the request's changed files, in one
folder: `_compagnon/changes/<name>/`, where `<name>` is the change's short
name, such as `add-dark-mode`. The folder holds the four parts of the plan:

- `proposal.md`: why;
- `specs/`: what will be true afterwards;
- `design.md`: how;
- `tasks.md`: the steps.

The request's description may also name that folder, in
its "compagnon" section, on the line `- compagnon change:`, if the
developer filled it in.

## Where the points to discuss are

Before you see the plan, Claude's reviewers have already challenged it.
What they found, and how each point was answered, is written in
`review.md`, in the same folder. Start there: it shows you what is still
open, and which parts of the plan to read most closely.

## On GitHub

1. **Open the changed files.** In the pull request, click the
   "Files changed" tab. Find the files under `_compagnon/changes/<name>/`.
2. **Comment on a line.** Move the mouse over the line, then click the
   blue "+" that appears beside it. Write your comment, then click
   "Start a review" to gather several comments and send them together, or
   "Add single comment" to send this one now. Without a mouse, move to the
   line with the Tab key: the same comment button appears, and a screen
   reader announces it as a button to add a comment. You can also write
   your comments in the "Conversation" tab, naming the file and the line.
3. **Send your answer.** Click "Review changes" (at the top right of the
   changed files; GitHub's newer page may call it "Submit review"). Write
   a short summary, then choose one:
   - to ask for changes: "Request changes";
   - to approve: "Approve";
   - to comment without deciding: "Comment".

   Then click "Submit review".

If you cannot find a button, look for the action rather than the word:
GitHub renames its buttons from time to time.

## After your comments

You do not edit the plan yourself. The developer opens Claude Code and
asks Claude to take your comments into account, for example:

<div class="example">
<p class="example-title">Example</p>

```text
> Take the comments on the pull request into account in the plan
⏺ Bash(gh pr view 42 --comments)
  ⎿ 2 review comments on specs/ui/theme/spec.md and tasks.md
⏺ Update(_compagnon/changes/add-dark-mode/specs/ui/theme/spec.md)
  ⎿ Updated with 3 additions and 1 removal
⏺ Both comments are answered in the plan. Push it to the same pull
  request and ask for a new review.
```

The developer relays your comments; you read the new version on GitHub.

</div>

Claude updates the plan, and the developer sends the new version to the
same request. Read the parts that changed, answer your comments, and
approve when the plan says what you want. Only then does Claude build.

## Next step

[Building and filing away](build-and-file.md) What happens once you approve.
