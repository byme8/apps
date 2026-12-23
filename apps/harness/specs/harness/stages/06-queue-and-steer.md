# Stage 06 — Queue and steer

status: passed

## Scope

Sending while the agent is busy: R14, R15, R16, and R11 and R17 for queued messages; D11, D19, D20.

## Files

- `src/thread/queue.rs`: the queue and what happens to a message in each state.
- `src/thread/steering.rs`: the messages steered into the running turn and what became of each.
- `src/store/record.rs`: the send mode per harness id, and queued messages in the thread record.
- `src/ui/pane/queueing.rs`, `src/ui/pane/composer/send_button.rs`, `src/ui/pane/composer/queue_list/`.
- `server/src/protocol.ts`, `server/src/providers/claude/session/{steering,turn,turns}.ts`.
- `docs/ui-ux.md` section 6, "Queue" and "Message box, options bar and status line", and section 8 for the keys.

## Steps

1. While the thread is Working or Waiting, the Send button shows the active mode, Queue or Steer, with a menu to change it. The choice is saved per harness at once. Without steering support there is no menu and the mode is Queue.
2. Support is the `steering` flag in the harness definition the server sends.
3. Steer sends the `steer` command with the message's id. The Claude provider passes it to the Agent SDK with priority `next`, so the running turn reads it at its next step.
4. An accepted message stays in the transcript. The refusal `noTurn` (no turn is running any more) puts it at the front of the queue; any other refusal does the same, holds the queue and says why in the conversation.
5. The user's message appears once: the app adds it when it is sent, and the provider does not echo it.
6. `turnEnded`, and `failed` while the session lives, name in `unread` the steered messages the agent has not read. After Stop or a failure they leave the transcript and go to the front of the queue, in order; the ones it has read stay in the conversation (D20). When a turn ends normally with unread ones, `continues` says that the agent goes on with them as the next turn.
7. The next queued message goes out when a turn ends normally. After any other end or a failure the queue is held, and a Send next button releases it.
8. A queued message can be edited in place, removed, or steered now when steering is supported.
9. The queue is saved with the thread after every change, a message being edited with its edited text, and comes back held after a restart. Opening the thread sends nothing.

## Demo

While a thread works, press Enter on two messages: both wait above the input. Edit one, remove the other; the edited one goes out when the turn ends. Switch to Steer, send "stop after the first file" mid-turn, and the running turn follows it. Steer again and press Stop: the message is now first in the queue, and Send next sends it. Queue one more, restart: the mode is still Steer and the message is still waiting.

## Exit criteria

- R14 holds: three queued messages are sent as three turns, in order.
- R15 holds: changing the mode in one Claude thread changes it in all Claude threads, and it survives a restart.
- R16 holds: a steer sent as the turn ends is either in the transcript or in the queue, never in both and never lost; one steered just before Stop is in the queue if the agent had not read it, and stays in the conversation if it had.
- After Stop, a failure or a restart, no queued message is sent until Send next.
