# Disk Cleanup

The UI/UX rules (RULE-ui-*) and the baseline `docs/ui-ux.md` live in `../Core/CLAUDE.md` and apply here; Disk Cleanup depends on the kit by git tag on `NoBS-OS/core`; the dev tools need the Core checkout at `../Core`.

@../Core/CLAUDE.md

- RULE-build-check: Run `bun tools/build-check.ts` once when a feature is complete and include its output in the report; during work, only build (`bun tools/dev.ts build`).
- RULE-line-limit: No source file over 256 lines; build-check enforces it.
- RULE-dev-commands: Every dev command goes through `bun tools/dev.ts build|test|lint|run|shot|release`; build arguments live only in `tools/cargo-args.ts`, and exceptions are listed there with a reason.
