# Stage 11 — Agent console

status: passed

## Scope

With `--fake`, a second window in which the user plays the model by hand, while the first shows how it looks: D22, D23. Built after the fake agent, before stage 4.

## Files

- `server/src/providers/fake/`: a session that is driven from outside instead of by a scenario.
- `src/console/**`: the second window, opened only with `--fake`. The rest of the app does not know it (R7).
- `server/src/protocol.ts`: one method that only the fake provider accepts.

## Steps

1. `--fake` opens two windows side by side: Harness on the right, the console on the left. Each can be moved and sized on its own; closing Harness closes both, closing the console leaves Harness running.
2. What the console does goes through the server and the fake session, the same way a real agent's updates do. It never writes into the app's state directly, or it would not show what a real agent shows.
3. The console lists what the app sent, as it happens: messages with their citations, answers to permissions and questions, changed options, Stop.
4. A text field streams what is typed as the agent's reply, at the chosen speed. Enter sends, Shift+Enter breaks the line. Several entries continue the same turn.
5. Buttons for everything else, each opening a small form that is already filled in, so that one press gives something sensible and every field can be changed: Think, Read, Edit, Create file, Command, Any tool, Ask permission, Ask a question, Plan. A tool that was started stays in the console until it is finished there: its output, Done or Failed.
6. Ending: End turn, with every stop reason; Sign-in error, Agent error, Crash, Server exit.
7. A turn starts when the app sends a message, and stays open until the console ends it. The console can also act while no turn runs, as background work does.
8. Play a scenario: any scenario by name, into the same conversation, to take over by hand where it ends or where `@n` stops it.
9. Save as scenario: what was played by hand becomes a scenario file, ready to be replayed and pictured.

## Demo

Start with `--fake`. Send "hello" on the right; it appears on the left. Type a reply on the left and watch it stream on the right. Press Edit, change the new text, ask for permission; press Yes on the right and see the answer on the left; finish the tool. Ask a question, answer it, end the turn. Save it as a scenario and play it again.

## Exit criteria

- Every update of the protocol can be produced from the console, and what the app sends back is seen there.
- Stop on the right ends the turn, and the console says so and offers no actions on it any more.
- Without `--fake` there is no console and the server refuses its method.
- A saved scenario plays the same as it was made by hand.
