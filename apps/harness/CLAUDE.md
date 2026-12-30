@../../CLAUDE.md

# Harness

Desktop app that drives the coding agents installed on the machine. The core is Rust, the UI is React in a Tauri 2 window, because agents answer with HTML pages. The app talks to its own TypeScript server in `server/`, which runs on the machine's Bun or Node. The specs are `specs/harness/spec.md` and `specs/web-ui/spec.md`.

T3 Code (`github.com/pingdotgg/t3code`) is the reference for how such an app looks and solves a problem: look there before designing a feature it also has. For example, a conversation handed to another agent is `docs/user/portable-handoffs.md`, `packages/provider-core/src/server/handoffBudget.ts` and `apps/server/src/orchestration-v2/ContextHandoffDelivery.ts` there.

- RULE-build-check: Run `bun tools/build-check.ts` once when a feature is complete and include its output in the report; during work, only build (`bun tools/dev.ts build`).
- RULE-line-limit: No source file over 256 lines, and at most 16 source files directly in one folder; build-check enforces both.
- RULE-dev-commands: Every dev command goes through `bun tools/dev.ts build|test|lint|style|run|live|check|snapshot|release|install`; build arguments live only in `tools/cargo-args.ts`, and exceptions are listed there with a reason.
- RULE-providers: Only code in `server/src/providers/` names an agent; the rest of the server and the app work with any provider.
- RULE-no-login: Harness never signs in to an agent and never reads its credentials; the user signs in with the agent's own command.
- RULE-fake-agent: UI work and tests use the fake agent (`bun tools/dev.ts run --fake`), not a real one; the exception is a stage's demo that asks for a real agent.
- RULE-generated: `web/src/link/types/` and `packages/ui-kit-web/src/theme.css` are generated (`tools/types-gen.ts`, `tools/theme-gen.ts`). Change the Rust types or the kit, never these files.
- RULE-hostile-pages: A page is hostile and every message from it may be forged. What it asks for counts only through `takeAction`.
- RULE-stored-versions: A change of a stored type raises its `version` and keeps a reader for every older one, with a test in `src/store/tests/`.
- RULE-own-data: A test, check or demo sets `HARNESS_DATA_DIR` and `HOME` to a temp folder. `~/.apps/harness` holds the user's conversations.
- RULE-project-tools: `.claude/harness.json` in a project's folder, `{ "tools": ["Bash", "Read"] }`, limits Claude's built-in tools there; MCP tools stay. Without it Claude has its default set. Keep `WebFetch` in the list, or the `web-fetch` agent cannot start.
