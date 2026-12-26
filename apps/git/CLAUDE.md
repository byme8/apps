# Git

Git client built on gpui and the shared kit `ui-kit-gpui` (a workspace dependency on `../../crates/ui-kit-gpui`; the kit's UI rules are `../../CLAUDE.md` and the baseline `../../docs/ui-ux.md`). It lets you see how branches relate, compare any two refs, check out, cherry-pick, pull, push, stage and commit, clean up merged branches and propagate merges along a branch flow. Specs of single features are in `specs/`.

Code: git processes start in `src/git/cmd.rs`; git data and operations live in `src/git/`; the window and its panes in `src/ui/` (compare views in `src/ui/compare/`); syntax colouring in the kit (`../../crates/ui-kit-gpui/src/highlight/`); recent repositories and remembered tree state in `src/recent.rs` and `src/tree_state.rs`; end-to-end tests in `src/e2e/`; local history (every change while a repository is open, kept in memory, and restoring from it) in `src/git/history*.rs` and `src/ui/history*.rs`, where `history_check.rs` and `history_write.rs` are the only code that writes or deletes the user's files for a restore.

@../../CLAUDE.md

- RULE-build-check: Run `bun tools/build-check.ts` once when a feature is complete and include its output in the report; during work, only build (`bun tools/dev.ts build`).
- RULE-line-limit: No source file over 256 lines; build-check enforces it.
- RULE-dev-commands: Every dev command goes through `bun tools/dev.ts build|test|lint|run|shot|snapshot|release`; build arguments live only in `tools/cargo-args.ts`, and exceptions are listed there with a reason.
- RULE-e2e: End-to-end UI tests live in `src/e2e/` and run with `bun tools/dev.ts test e2e::` (single-threaded, LLVM-built); one test runs with `bun tools/dev.ts test e2e::<module>::<name> -- --exact`. Tests build scratch repositories in the OS temp directory with git's system and global config disabled, delete only the repository they created, and never touch the network or the user's repositories.
- RULE-git-layer: Every git process, tests and fixtures included, starts through `src/git/cmd.rs`, which hides the console window; clippy (`clippy.toml`) rejects any other `Command::new`. `src/git/` holds plain data only (no gpui types).
- Branch flow: a committed `.branchflow.yml` at a repository's root names its main branches (exact names or patterns such as `epic/*`) and, for each, which branches it propagates into and which it may be merged into by hand. The branch panel lists the flow's branches first, in file order; Propagate previews every step and stops at the first conflict. Code: `src/git/flow*.rs`, `src/ui/flow*.rs`, `src/ui/propagate*.rs`.
