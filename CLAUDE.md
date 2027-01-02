# Core

`docs/ui-ux.md` is the UI/UX baseline: the recorded state of the interface, shared by every app that uses `ui-kit-gpui/`. It is only useful while it matches the code. Apps import this file with `@../../CLAUDE.md`. Paths below are relative to the repository root, which is `../../` from an app; the kit is `crates/ui-kit-gpui/`.

## UI/UX baseline

- RULE-ui-doc-sync: A change in Core or in an app to anything the baseline describes updates `docs/ui-ux.md` in the same change, without asking first.

  This is standing approval to edit that one document; it overrides the global "propose documentation first" rule for it and nothing else. What it describes: layout metrics (section 2), colour tokens and fill strengths (3), type (4), spacing and radii (5), components and their states (6), motion timing (7), keys and mouse behaviour (8), wording rules (9), accessibility status (10), kit API and adoption steps (11). A new component or pattern gets its own entry in section 6, marked "kit" or "pattern (<App>)"; an app's own screens (for example Record's waveform editor) are entries marked "pattern (<App>)". A change that touches none of these leaves the document alone.

  Harness's web components are not described here.

- RULE-ui-doc-values: Every value in the baseline is copied from the code, and a colour change re-measures the contrast table in section 3.

  No estimates and no values from memory. If the code and the document disagree and the code is the intended state, fix the document; if it is not, say so before changing either.

- RULE-ui-baseline-images: After an intended visual change, capture it and look at the result before calling the change done.

  The kit's baseline images in Core's `docs/img/` are regenerated with the commands in section 13; an app captures its own screens with `bun tools/dev.ts shot` (which runs `tools/shot.ts`) into the app's own `docs/img/`. Harness uses `bun tools/dev.ts snapshot <scene>` instead, into `snapshots/<platform>/`.

- RULE-ui-doc-decisions: A UI decision that section 12 lists as open is not settled silently — raise it, and once decided, move it out of section 12 into the section it belongs to.

  Every edit to the document bumps the version and date on its first line. Finish a UI change by naming the sections of the baseline that were updated.

- RULE-ui-kit-boundary: Look-and-feel code another app could use goes in `ui-kit-gpui/`; an app's own screens stay in its own `src/`.

  When a pattern moves into the kit, change its entry in section 6 from "pattern (<App>)" to "kit" and update the "what is in the kit" list in section 11.

## Reviews

Both are saved workflows, started by name with the Workflow tool. They only read: no build, no tests, no fixes.

- RULE-plan-review: A plan is reviewed with `planreview` (`.claude/workflows/planreview.js`), args `{ plan: "<absolute path>" }`.
- RULE-code-review: A change is reviewed with `codereview` (`.claude/workflows/codereview.js`), once, and only after the user said "keep" or asked for a review.

  Without args it takes the uncommitted work; `{ ref: "master...pins", folder: "<absolute path of the worktree>" }` takes a branch, `{ paths: [...] }` a part of a shared tree.
