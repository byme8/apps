# Stage 09 — Install

status: built; not checked in the installed app with the real agent: quitting and `kill -9` while a command runs (R18)

## Scope

The installed app: R7, R18; D8, D12, D14. Its demo is the Goal. There is no second real harness in this spec (D16).

## Files

- `brand/gen.ts`, `brand/icons/harness.svg`, `apps/harness/build.rs`, `apps/start/src/brand.rs`: the icon, as commit `97b7fc5` did for Whisper.
- `README.md` at the root: the app in the layout list.
- `apps/harness/snapshots/`, `docs/ui-ux.md` sections 11 and 13.

## Steps

1. Generate the icon. Propose its colour and shape to the user before committing to one.
2. Capture the snapshots, look at them, then run `bun tools/build-check.ts` and `bun tools/dev.ts install`.

## Demo

Quit the app and move `~/.apps/harness` aside. Open the installed app from Finder and play the Goal through from the empty state, then quit and move the folder back; never delete it.

## Exit criteria

- The Goal works in the app started from Finder, not from a terminal.
- R7 holds: outside `server/src/providers/`, `rg` finds no harness id and no harness-specific branch.
- R18 holds in the installed app with the real agent: after a quit and after `kill -9`, each while a command runs, no process remains.
- Start lists Harness with its icon.
- `bun tools/build-check.ts` passes; its output is in the report.
