# Task Manager

Windows process manager built on gpui and the shared kit `ui-kit-gpui` (git tag on `NoBS-OS/core`; the dev tools need the Core checkout at `../Core`; the kit and its UI rules live in `../Core`: `../Core/CLAUDE.md`, `../Core/docs/ui-ux.md`).

@../Core/CLAUDE.md

- RULE-build-check: Run `bun tools/build-check.ts` once when a feature is complete and include its output in the report; during work, only build (`bun tools/dev.ts build`).
- RULE-line-limit: No source file over 256 lines; build-check enforces it.
- RULE-dev-commands: Every dev command goes through `bun tools/dev.ts build|test|lint|run|shot|release`; build arguments live only in `tools/cargo-args.ts`, and exceptions are listed there with a reason.
- RULE-e2e: End-to-end UI tests live in `src/e2e/` and run with `bun tools/dev.ts test e2e::` (single-threaded, LLVM-built); one test runs with `bun tools/dev.ts test e2e::<module>::<name> -- --exact`. Tests use the scripted sampler and recording effects from `src/effects.rs` and never touch real processes, elevation or the network.
- RULE-specs: Behaviour is specified in `specs/task-manager/` (index plus one file per stage); a behaviour change updates the stage file that describes it.
