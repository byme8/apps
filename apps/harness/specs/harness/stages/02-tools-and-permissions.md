# Stage 02 — Tools and permissions

status: built; not checked: a request left open for ten minutes (30 seconds were), a `defaultMode` set in the Claude Code settings

## Scope

What the agent does, and the user's say in it: R7, R8, R9, R10 in full; D7, D17. The Waiting state.

## Files

- `src/acp/event.rs`, `src/acp/connection.rs`: tool calls, plans, permission requests, config options.
- `src/thread/{tool_call,permission,question,options}.rs`.
- `src/ui/{tool_card,permission_card,question_card,options_bar,plan}.rs`.
- `docs/ui-ux.md` section 6: "Conversation", "Tool card", "Permission card" and "Question card", each "pattern (Harness)".

## Steps

1. A tool call is one card, keyed by `toolCallId`: kind icon, title, status. `tool_call_update` changes only the fields it carries, but its `content` replaces the whole list.
2. Cards start collapsed, except a card with an open permission request. Expanded, a card shows text output, diffs and locations.
3. A diff goes through `DiffView`. `oldText` is absent for a new file. Create the view when the card is first expanded.
4. An unknown tool kind, content type or update type is shown generically or skipped with a log line; it never ends the turn.
5. A permission request can arrive before, with or after its tool call's first update; attach it by `toolCallId` and create the card if needed.
6. The buttons are the agent's options, in its order and with its names. `kind` only decides the look: allow or reject.
7. Several requests can be open in one thread. Each is answered on its own; the thread is Waiting while any is open.
8. The options bar under the input lists the session's `configOptions`: a select for `select`, a check box for `boolean` (advertise that capability). After a change, use the full list the agent returns, since one option can change another. Handle `config_option_update` as well.
9. If the agent sends no `configOptions` but does send `modes`, show the modes as one option.
10. Advertise `elicitation: { form: {} }`; without it the adapter removes Claude's question tool. `elicitation/create` becomes a card naming the agent, with its message, one control per schema property (text, number, yes/no, one choice, several choices), and Submit, Decline and Dismiss for `accept`, `decline` and `cancel`. Fill in defaults, check required fields before sending, and show links as plain text.
11. A schema the app cannot render is answered with `decline` and a line in the transcript, so the turn does not hang.

## Demo

Ask for a small edit to a scratch file while in a mode that asks. A card shows the diff and the agent's buttons; Allow once applies the edit, and the file on disk has changed. Repeat with Reject: the file is unchanged and the agent says so. Ask Claude to put a multiple-choice question to you, answer the card, and the reply uses the answer. Pick another model and the next turn uses it.

## Exit criteria

- R8 holds: a new thread shows the values that `session/new` returned, and the app sent no option. With `defaultMode` set in the Claude Code settings to an available mode, that mode is the one shown.
- A question with several choices, one with a required field left empty, and a declined one all behave as described; Stop closes an open question.
- R9 holds: a request left open for ten minutes is still open; a long command is shown in full and wraps.
- R10 holds: Stop during an open request closes its card as cancelled and the thread becomes Idle.
- R7 holds: `rg` finds no harness id in `src/ui/`.
- A tool call that fails shows as failed, with its output.
- Two open requests can be answered in either order.
