# Stage 04 — Switch agents

status: pending

## Scope

R9, R10; D2, D4.

## Files

- `src/ui/pane/model_picker/`: groups of models per harness, search over all of them, the shortcuts.
- `src/ui/pane/{options_bar,actions,mod}.rs`, `src/ui/shell/{connect,pane_events,threads}.rs`: a pane whose harness changes.
- `src/store/`: options per harness in a thread; sessions per harness.
- `src/ui/sidebar/`, `src/ui/cite/`, notes and dialogs that name "the agent".
- `server/src/providers/fake/index.ts`, `server/src/providers/index.ts`: with `--fake`, a second harness "Second fake agent" with its own models and no steering, so that the difference shows.
- `docs/ui-ux.md`: the entry of the model picker, with a new version.

## Steps

1. The models of a harness that is not the current one come from its offer. A Ready harness without an offer is listed with its name and one row, "Default model".
2. Picking a model of another harness closes the old session, changes the thread's harness at once and shows the new one's options. It is blocked, with the reason, while a turn runs, a message waits for the agent or a request is open. The new agent starts with the next keystroke (R2), not with the pick, also when the input already holds text. Picking its effort or mode starts nothing.
3. Effort, mode and switches belong to the harness. Never carry a mode over: Bypass in one agent must not become anything in the other.
4. Send mode follows the harness; a queued message goes to the agent that is current when it is sent. After a switch the queue is held. Pictures that the new agent does not take stay in the message box and block sending, with a text that says why.
5. A harness that is not Ready is not in the picker. If it is the thread's current one, the thread stays readable and the picker offers the others.
6. The entry keeps the harness that wrote it, and what an agent gets of the conversation names the writer of each reply. The conversation itself shows no name at a reply; the note about the context marks the change of agent. A break ends the sessions of every agent of the thread.
7. The console of the fake agent follows the thread to the second one.

## Demo

`bun tools/dev.ts run --fake`: talk to the first fake agent, pick a model of the second, send: the note, and it repeats what it was told. Go back: only the entries in between are sent.

## Exit criteria

- R9: models of all Ready harnesses are listed and found by the search; while a turn runs the others cannot be picked and the picker says why.
- R10: going back uses the first session id again and sends only the missed entries.
- The options of each harness are as they were left, also after a restart.
- Switching, changing the new agent's effort and then typing nothing leaves no process and no session.
- Snapshots of the picker with one and with two harnesses, light and dark.
