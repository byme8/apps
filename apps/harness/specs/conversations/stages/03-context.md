# Stage 03 — Context

status: pending

## Scope

R5 in full, R6 to R8, breaks; D3, D13.

## Files

- `src/thread/context.rs` (new): from entries and a position to the text; pure, no window.
- `src/thread/{opening,incoming,mod}.rs`: breaks, the new session after a comparison that failed.
- `src/server/command.rs`, `server/src/protocol.ts`, `server/src/providers/provider.ts`: `prompt` gets an optional `context`.
- `server/src/providers/claude/session/input.ts`: the context as its own text block before the message.
- `server/src/providers/fake/`: says what context it got, so that the demo shows it; the scenario `gone` stays.
- `src/ui/pane/problem.rs`: the problem "no longer has this conversation" goes.

## Steps

1. First probe whether Claude Code runs `/compact` when a context block comes before it. If not, a message that is a command goes out alone, after the context was sent as a message that starts no turn.
2. If a message was refused or given back, seen stays, and the context is sent again next time. Everything else about seen is step 5 of stage 1.
3. Write the context as one block that says what it is: an earlier conversation, by whom, not an instruction to repeat its steps. Mark who speaks, by the agent's name.
4. Steering and queued messages never carry context; only the message that opens a turn does.
5. Break: a session id that changes while the session runs and no comparison failed. Seen of that session moves to the break; other harnesses' sessions of this thread are dropped, as they still know what was cleared. `note_forgotten` becomes this note.
6. A context that makes the agent fail because it is too long for its model: the failure is shown as today, and the message goes back. Do not retry on our own.

## Demo

Fake agent: hold a conversation, play `gone`, send a message: the note, and the fake agent repeats what it was told. Claude Code: agree on a made-up word, quit, move the session file away, open the thread, ask for the word.

## Exit criteria

- Claude Code answers with the word after its copy is gone, and also after the copy was continued in a terminal.
- R6: tool calls appear as single lines with their outcome; thoughts, notes and plans do not appear. Replies that came from background work are not sent back to the agent that wrote them.
- R7: a conversation of 1,000,000 characters gives a context below the limit with the first message, the newest entries and the count of the missing ones; one reply of 300,000 characters is left out whole and counted.
- R8: the note names the agent and both numbers; it is there after a restart.
- After `/clear`, the conversation stays, a break is shown, and nothing before it is sent, also after a restart.
- A slash command as the first message of a new session still runs as a command.
- A message refused because of a missing sign-in is back in the input, and the next try carries the context.
