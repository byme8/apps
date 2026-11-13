# Disk Cleanup

`crates/ui-kit-gpui/docs/ui-ux.md` is the UI/UX baseline: the recorded state of the interface, shared with other projects that use `crates/ui-kit-gpui`. It is only useful while it matches the code.

## UI/UX baseline

- RULE-ui-doc-sync: A change to anything the baseline describes updates `crates/ui-kit-gpui/docs/ui-ux.md` in the same change, without asking first.

  This is standing approval to edit that one document; it overrides the global "propose documentation first" rule for it and nothing else. What it describes: layout metrics (section 2), colour tokens and fill strengths (3), type (4), spacing and radii (5), components and their states (6), motion timing (7), keys and mouse behaviour (8), wording rules (9), accessibility status (10), kit API and adoption steps (11). A new component or pattern gets its own entry in section 6, marked "kit" or "pattern". A change that touches none of these leaves the document alone.

- RULE-ui-doc-values: Every value in the baseline is copied from the code, and a colour change re-measures the contrast table in section 3.

  No estimates and no values from memory. If the code and the document disagree and the code is the intended state, fix the document; if it is not, say so before changing either.

- RULE-ui-baseline-images: After an intended visual change, regenerate `crates/ui-kit-gpui/docs/img/*.png` with the commands in section 13 and look at the result before calling the change done.

- RULE-ui-doc-decisions: A UI decision that section 12 lists as open is not settled silently — raise it, and once decided, move it out of section 12 into the section it belongs to.

  Every edit to the document bumps the version and date on its first line. Finish a UI change by naming the sections of the baseline that were updated.

- RULE-ui-kit-boundary: Look-and-feel code another app could use goes in `crates/ui-kit-gpui`; Disk Cleanup's own screens stay in `src/`.

  When a pattern moves into the kit, change its entry in section 6 from "pattern" to "kit" and update the "what is in the kit" list in section 11.
