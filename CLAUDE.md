<!-- compagnon:begin — managed by compagnon; `compagnon update` rewrites this block, edit outside it -->
## Spec-driven development with compagnon

This repository follows spec-driven development with compagnon.

- `.compagnon/specs/` describes the current behavior and is authoritative.
- `.compagnon/decisions/` holds accepted architecture decisions: follow them, do not re-debate them.
- For any change of behavior, start with `/compagnon:propose`, then implement it with `/compagnon:apply`. Do not modify behavior without a compagnon change.
- Trivial fixes (typos, documentation wording) are exempt.
- Run `compagnon validate` before committing.

Installed commands: `/compagnon:propose`, `/compagnon:explore`, `/compagnon:apply`, `/compagnon:sync`, `/compagnon:archive`, `/compagnon:update`, `/compagnon:onboard`, `/compagnon:configure`.
<!-- compagnon:end -->
