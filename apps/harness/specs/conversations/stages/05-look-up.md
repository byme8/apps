# Stage 05 — Look up

status: pending

## Scope

R11; D3, D15.

## Files

- `server/src/lookup.ts` (new), `server/src/protocol.ts`, `src/server/{event,command,wire}.rs`: the server asks the app, the app answers.
- `server/src/providers/provider.ts`: a provider gets a `lookup` it can offer to its agent.
- `server/src/providers/claude/session/query.ts`: an MCP server inside our own process, made with the Agent SDK, and its tools allowed without a question.
- `server/src/providers/fake/`: a step that looks something up.
- `src/thread/context/look.rs` (new): the search over the entries of one thread; `src/ui/pane/answering/mod.rs` (new): the pane's answer.

## Steps

1. Two tools. `search_conversation(words)`: at most 20 matches, newest first, each with position, who, and about 300 characters around the match; all words must occur, upper and lower case are the same. `read_conversation(position, count, from?)`: whole entries, tool output included, at most 30,000 characters, and the position to go on from. `from` goes on inside an entry that is longer than one answer.
2. The search reads the thread's entries one by one; the database has no text search and one conversation does not need it. It runs in the pane over the conversation in memory, in parts, so that the window is not held up and unsaved entries are found too.
3. The server fills in the thread. The agent cannot name another one, and the app answers only from entries after the last break.
4. The context (R6) says in its first lines that these tools exist and that positions are given.
5. Allow exactly these two tools, by name, and nothing else of the user's permission settings changes. A plan or read-only mode must not block them.
6. The calls appear in the conversation like any other tool call. Their results are not found again by the next search, nor is the message that started the running turn.
7. No answer within 10 seconds is an error to the agent, not a turn that hangs. The app may be shutting down.

## Demo

With Claude Code: an old thread whose agent copy is gone and whose middle part was left out; ask for a detail from that part; the agent searches and answers.

## Exit criteria

- R11: Claude Code finds a detail from the omitted part without a permission request, in the default, plan and accept-edits modes.
- A search for a word that is only in another thread, or only before a `/clear`, finds nothing; reading a position before the break gives nothing.
- `read_conversation` gives the full output of a command that the context showed as one line.
- Removing the thread while the agent searches ends the turn cleanly.