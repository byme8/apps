# NoBS Start

Keyboard launcher built on gpui and the shared kit `ui-kit-gpui` (a workspace dependency on `../../crates/ui-kit-gpui`; the kit's UI rules are `../../CLAUDE.md` and the baseline `../../docs/ui-ux.md`).

@../../CLAUDE.md

- RULE-build-check: Run `bun tools/build-check.ts` once when a feature is complete and include its output in the report; during work, only build (`bun tools/dev.ts build`).
- RULE-line-limit: No source file over 256 lines; build-check enforces it.
- RULE-dev-commands: Every dev command goes through `bun tools/dev.ts build|test|lint|run|shot|release`; build arguments live only in `tools/cargo-args.ts`, and exceptions are listed there with a reason.
- RULE-specs: Behaviour is specified in `specs/launcher/spec.md`; a behaviour change updates it.
