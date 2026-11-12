# Audio

The UI/UX baseline is `../DiskCleanup/crates/ui-kit/docs/ui-ux.md`, shared with Disk Cleanup. Audio depends on the kit by path, so the document is edited in place in the DiskCleanup repository.

## UI/UX baseline

- RULE-ui-doc-sync: A change in Audio to anything the baseline describes updates `../DiskCleanup/crates/ui-kit/docs/ui-ux.md` in the same change, without asking first.

  Standing approval for that one document only. Audio's own screens (waveform editor, microphone priority list, recording panel, live level meter) get section 6 entries marked "pattern (Audio)"; a new kit component gets a "kit" entry.

- RULE-ui-doc-values: Every value in the baseline is copied from the code, and a colour change re-measures the contrast table in section 3.

- RULE-ui-baseline-images: After an intended visual change, capture Audio with `bun ../DiskCleanup/crates/ui-kit/tools/shot.ts` into `docs/img/` and look at the result before calling the change done.

- RULE-ui-doc-decisions: A UI decision that section 12 lists as open is not settled silently: raise it, and once decided move it out of section 12. Every edit bumps the document's version and date.

- RULE-ui-kit-boundary: Look-and-feel code another app could use goes in `../DiskCleanup/crates/ui-kit`; Audio's own screens stay in `src/`.
