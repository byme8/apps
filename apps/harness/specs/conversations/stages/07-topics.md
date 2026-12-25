# Stage 07 — Topics

status: pending

## Scope

R7 in full, R19, R20 and the part of R8 that opens; D13, D19.

## Steps

1. A provider gets one more ability: answer a request with its small model, in a given form. Claude Code: a separate query of the Agent SDK with Haiku, no tools, none of the user's settings, hooks or MCP servers, and no stored session. The fake agent: an answer that can be predicted, with a delay and a failure that the console can ask for.
2. The small model gives the position where each segment starts and its topic, from which Harness makes the ranges (more than one if the conversation came back to a topic). For each topic it gives a title, a short mention, whether it is finished, which topics it builds on, and its text by R19. Harness checks the answer: every entry belongs to a topic, no position is invented, the last entry is in the last topic. An answer that does not pass counts as a failure.
3. Harness, not the model, puts the context together from the topics and the entries, so that the limit always holds. All that is said of older topics may take at most a quarter of it. At least 16,000 characters of the newest entries go in word for word, also across the border of the last topic, so that a wrong border never costs them. When there are too many, the oldest unconnected ones are only counted.
4. The conversation can be longer than the small model's window: it goes in parts, and each part gets the topics so far, so that it can go on with one of them. Measured on 24 December with Haiku: a part of 170,000 characters takes 13 to 16 s and about 138,000 tokens. Worked out from that: 200,000 characters take 2 requests and about 30 s, 1,000,000 take 6 and about 1.5 minutes, 5,000,000 take 30 and about 7 minutes.
5. The new collection is written by a build whose users already have a `harness.db`: opening an older file must work, and no type that is stored already changes here (stages 3 and 5 raise `entries` to version 2).
6. While it runs, the conversation shows it as a line that is working, with how far it is. Stop ends it and gives the message back (R12).
7. The note about the context opens in place and lists the topics with their text, also after a restart.
8. `/clear` drops the stored topics. Remove erases them, and forget and shrink treat them like the rest.

## Demo

Fake agent: a stored conversation of 1,000,000 characters whose session is gone. Send a message: the line that is working, the note, open it and read the topics. Claude Code: the same with a conversation that goes from one matter to a second, to a third, and back to the first; then ask about the last one, about a decision in the first, and about a detail that was only mentioned.

## Exit criteria

- A context of up to 64,000 characters has no request to the small model and is sent word for word.
- R7: a longer one stays below the limit, holds the newest entries of the last topic word for word, and mentions every other topic or counts it.
- R19: in the demo with Claude Code the topics are the ones that were talked about, the return to the first is seen, and the agent names the user's decision in their words. It searches for the detail. Its session list has no session from the compaction.
- A conversation about one single matter has one topic, and its opening message arrives word for word.
- R20: a second lost session has only the entries read that came since the first. After Remove the topics' words are in no file.
- A compaction that fails, is stopped, gives a wrong form, or is refused by the usage limit: the message goes out by R20, or comes back after Stop. Nothing hangs.
- The new line, the closed note and the open note are in the snapshots, light and dark.
