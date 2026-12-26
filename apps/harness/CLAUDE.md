@../../CLAUDE.md

# Harness

Desktop app that drives the coding agents installed on the machine, built on gpui and the shared kit `ui-kit-gpui` (a workspace dependency on `../../crates/ui-kit-gpui`). The app talks to its own TypeScript server in `server/`, which runs on the machine's Bun or Node. The spec is `specs/harness/spec.md`.

T3 Code (`github.com/pingdotgg/t3code`) is the reference for how such an app looks and solves a problem: look there before designing a feature it also has. For example, a conversation handed to another agent is `docs/user/portable-handoffs.md`, `packages/provider-core/src/server/handoffBudget.ts` and `apps/server/src/orchestration-v2/ContextHandoffDelivery.ts` there.

- RULE-build-check: Run `bun tools/build-check.ts` once when a feature is complete and include its output in the report; during work, only build (`bun tools/dev.ts build`).
- RULE-line-limit: No source file over 256 lines, and at most 16 source files directly in one folder; build-check enforces both.
- RULE-dev-commands: Every dev command goes through `bun tools/dev.ts build|test|lint|style|run|snapshot|release|install`; build arguments live only in `tools/cargo-args.ts`, and exceptions are listed there with a reason.
- RULE-providers: Only code in `server/src/providers/` names an agent; the rest of the server and the app work with any provider.
- RULE-no-login: Harness never signs in to an agent and never reads its credentials; the user signs in with the agent's own command.
- RULE-fake-agent: UI work and tests use the fake agent (`bun tools/dev.ts run --fake`), not a real one; the exception is a stage's demo that asks for a real agent.
