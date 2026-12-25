# Conversations belong to Harness

The other half of this work is the spec `specs/forget-history/` of the repository `byme8/rust_database`. This spec changes the first one, `specs/harness/spec.md`; see Decisions, D9.

## Goal

Open Harness and click a thread from last month: the whole conversation is there at once and no agent starts. Claude Code has long deleted its own copy; type a message and it answers knowing what was said. Then pick a model of another agent in the model picker and type again: the other agent goes on in the same thread with the same conversation, and looks up an old detail when it needs one. Start Harness a second time: a second window shows the same threads. Remove the thread, and its text is no longer on disk.
Until Codex has its own spec, the second agent in this demo is a second fake agent.

## Concept

Terms:
- **Conversation**: the entries of a thread, in order. Harness's own copy, in the database, is the only one that counts.
- **Entry**: one thing shown in a conversation: a message of the user, a reply, a thought, a note, a tool call or a plan. It has a **position**, a number that only grows within its thread and is never used again.
- **Session**: an agent's own conversation. A thread has at most one current session per harness.
- **Seen**: the position up to which a session knows the conversation.
- **Mark**: the id of the last message in the agent's own copy that Harness knows of, as the agent names it.
- **Context**: the part of the conversation that a session has not seen, written as text and sent to the agent with the user's next message.
- **Offer**: the options (models, effort, mode) and slash commands a harness last offered in a folder, without their current values. It lets a thread show them while no agent runs.
- **Break**: a note in the conversation, added when the user clears the agent's conversation. Agents get nothing from before the last break.

Model:
- Database file `~/.apps/harness/harness.db`, collections: `app` (one record: last harness, send modes, sidebar width, collapsed folders, tabs, the counter for ids), `groups`, `threads` (folder, title, group, current harness, options picked per harness, unsent text, times, `removed`), `sessions` (thread, harness, session id, mark, ids of messages sent since the mark, seen), `offers` (harness, folder), `entries` (thread, position, harness, content, delivery of a user's message), `pieces` (entry, generation, number, text: a growing reply adds pieces and rewrites none; a tool call too large for one record gets a new generation when it changes), `pictures` (thread, entry, file name). Until stage 2 a collection `conversations` (thread, last position) keeps the counter; then it moves into `threads`.
- Thread states stay as they are. New: a `Closed` thread shows its conversation, and typing in it starts its agent. `Loading` can hold a message that waits for the agent.

Rules:
- R1: What the window shows of a conversation comes from the database and from the running agent's updates, never from the agent's stored copy.
- R2: Opening or creating a thread starts no agent process. The agent starts when the user types in the thread's input, so that it is ready sooner, and at the latest when a message is sent. Unsent text that comes back after a restart starts nothing. An option picked while no agent runs is stored and set when the agent starts.
- R3: A message and its pictures are handed to the database before they are sent to the agent. Everything else a turn adds is saved at most one second after it appears, and at once when the turn ends, a request is answered or the app quits.
- R4: A tool call that was unfinished when the app ended is shown as cancelled after the next start. A message the agent never got is back in the input.
- R5: Before a session is used again, its agent's copy is compared. It is the same conversation if it contains the mark and every message of the user after it was sent by Harness. Otherwise, or if it is missing, the session is dropped and a new one starts with the context. The agent's copy is never shown, merged or changed.
- R6: When the session has not seen all entries, the next message carries the context: the user's messages and the agents' replies in full, one line per tool call with its title and how it ended, and `[picture]` for a picture. Thoughts, notes and plans are left out. It starts after the last break.
- R7: The context is at most 16,000 tokens, counted as 64,000 characters, and up to that size it is sent word for word. If it is longer, it is compacted by **topic**: a stretch of the conversation about one matter. The last topic gets the most room: the message that opened it and its newest entries word for word, and a summary of what lies between if it does not fit. An older topic that the last one builds on keeps what is needed from it. Every other one gets a short mention with its positions. The context says that the whole conversation can be searched. An entry is never cut in the middle.
- R8: The conversation shows a note whenever context was sent: to which agent, how many entries, how many were compacted or left out. The note opens and shows the topics and what the agent got of each. Entries that were sent word for word are not shown again.
- R19: The compaction is done when the user sends the message that needs it, by the small model of the agent that will receive it, without tools and without leaving a session behind. While it runs, the conversation shows it, and R12 holds. The model finds where the conversation changed its topic, also where it came back to an earlier one, says which topics are connected, and writes each one down. It keeps the goal and what is open, the user's decisions and corrections in their own words, files changed and why, commands and names exactly as written, and what was tried and did not work. It leaves out greetings, tool output and steps that were undone later; of two statements that disagree, the newer one wins.
- R20: The topics are stored with the position they reach to, and the next compaction reads only what came after it. They never cover anything from before the last break, and Remove erases them. If the compaction fails, the message goes out all the same: with the message that opened the conversation, the newest entries that fit, and a line that says how many are missing.
- R9: The model picker lists the models of every harness that is Ready. Picking one of another harness makes it the thread's harness from the next message on. While a turn runs, only the current harness's models can be picked. Each harness keeps the options picked for it in this thread; one that was never picked is shown as "Default", never with the value of another thread.
- R10: A thread that returns to an earlier harness uses that session again under R5, with only the entries it missed as context.
- R11: The agent has two read-only tools for its own thread's conversation: search it for words, and read entries from a position on. They never ask for permission, never reach another thread and never reach behind the last break.
- R12: While a message waits for the agent to start, the thread counts as Working: Stop gives the message back, further messages queue, and quitting or removing asks.
- R13: Harness never removes a thread by itself, whatever its age or size. Only the user's Remove does. It deletes the thread's entries, pictures, sessions and unsent text, and after the next quiet moment, or the next start at the latest, they are not in the database file or the images folder. The agent's own copy stays.
- R14: A removal that was interrupted goes on at the next start; the thread is not listed again.
- R15: The thread list, groups, tabs, settings and unsent text live in the database. `threads.json` is not read any more; it is deleted at the first start, and the list begins empty.
- R16: One Harness process holds the store, kept by `threads.lock`, which is taken before the database is opened. A second start asks the first process for a window and ends. From stage 6 on that is a second window; before, the first one comes to the front.
- R17: Two windows show the same threads, groups and settings. A thread is open in one window at a time; clicking it in the other brings up the window that has it. Closing one of two windows closes its tabs and stops nothing that works.
- R18: If the database cannot be opened, read or written, a note says that nothing is saved, and the file is left as it is. It is set aside, never deleted, only when it is certain to be damaged; a file that was cut off counts as damaged (user). A conversation that cannot be read says so in its place; the others keep working.

Main flow: click a thread → its conversation appears from the database → the user types → the agent's copy is compared (R5) and the agent starts → the message is saved, shown and sent → the reply is shown and saved → at the end of the turn mark and seen are saved.
Other flows:
- Agent forgot or differs: new session → note (R8) → context and message go out together.
- Switch: the user picks a model of B → B's options are shown from its offer → typing starts B; the message carries the context.
- Agent cannot start (not installed, signed out, folder gone): the conversation stays readable, the message goes back into the input, the problem is shown above it.
- Cleared: the user runs `/clear` → the agent's session changes while it runs → a break is added; the conversation stays.

Example: thread 12 has entries at positions 1 to 40, all from Claude Code; its session has seen 40 and mark `a1f`. The user picks a model of agent B and sends "now write the tests" (41). B has no session here, so it gets a new one with entries 1 to 40 as context; the note "Sent 38 earlier entries to B" is at 42, B's reply at 43 to 50, seen 50. The user goes back to Claude Code and writes "explain test 3" (51). Its copy still ends with `a1f`, so the same session gets entries 41 to 50 as context and the message. If the user had written to that session in a terminal, the copy would hold a message after `a1f` that Harness did not send, and a new session would get entries 1 to 50.

## Current state

As it was before stage 1; stages 1 and 2 are built since.

- `src/store/`: `Saved` holds everything of `threads.json` in memory; `Writer` writes the newest whole copy on its own thread; `state_file.rs` sets a broken file aside; `threads.lock` keeps a second Harness from writing, which peeks at the file instead. On this Mac the file holds one thread and no groups.
- `src/thread/transcript/`: `Entry { key, revision, content }`; `key` comes from a counter that only grows, so it can be the position. `Transcript::withdraw` removes an entry, `replace` swaps in a replayed conversation.
- `src/thread/opening.rs`: opening a thread with a session builds `replay` from the agent's history, and `last_said` finds out from it which steered messages the agent had read. `restore` sets picked options again one by one. `State` allows sending only from `Idle`; a draft opens a session at once.
- `src/ui/pane/messages.rs`: sent pictures are files in `images/` until the agent has read them, then deleted. `images::sweep` deletes files no thread refers to, but not while a set-aside `threads.json` exists.
- `src/ui/pane/model_picker/`: one column of models of one `ConfigOption`, whose `value` is that session's current one; closed while the thread is not connected.
- Server: `Session.resume` replays history (`providers/claude/history/`). Harness gives every prompt its own `uuid`. The Agent SDK has `getSessionMessages`, which reads the stored chain without starting the CLI. Starting may take up to 60 seconds.
- `src/ui/shell/dialogs.rs` `ask_to_remove`: asks only when the thread works or holds unsent text; its text says that the agent keeps its own copy.
- `src/ui/shell/mod.rs`: one `Shell` per process owns the store, the connection and all panes.
- `rust_database` at `b1b42e6`: synchronous, a commit takes about 5 ms, 1 MiB per record, ordered indexes on integers, delete plans of at most 4,096 records, no read-only open, errors are text. Its types need `Layout`, and bincode cannot read serde's untagged or skipped fields, which the wire types use. It names no licence, so `deny.toml` must accept a private crate.
- `cargo tree -p aharness` finds no `rustls` and no `aws-lc-rs`.

## Decisions

- D1: Harness's conversation is the source of truth; agents get it delivered. `user`
- D2: A thread can change its agent. `user`
- D3: Messages in full and tool calls as lines, and tools for the agent to look up the rest. `user`
- D4: Agents are switched in the model picker. `user`
- D5: What happened to an agent's copy outside Harness is ignored (R5). `user`
- D6: No limit on what is kept, only explicit removal; a window for cleaning up comes later. The dialog stays as today: it asks when the thread works or holds unsent text. `user`
- D7: Everything moves into the database; the old file holds nothing of value and goes. `user`
- D8: `rust_database` is a git dependency on the public repository `byme8/rust_database` at a fixed commit, as gpui is. `user`
- D9: Replaced in the first spec: the harness half of R1, R11, D1, D19's file, the terms Thread and Draft, the main flow where a draft creates a session, the "Folder gone" and "Session gone" flows, and under Out of scope "moving a thread between harnesses" and "more than one window". R12 there stays for the agent's copy. `code`
- D10: Stored types are Harness's own, separate from the wire types, so that a change of the protocol is no migration. `code`
- D11: Pictures stay files; the database holds their names. Large blobs belong in files, and one record holds 1 MiB. `code`
- D12: Entries do not use database references: a delete plan ends at 4,096 records, so a removal marks the thread first and deletes in batches. `code`
- D13: The limit of 16,000 tokens, as in T3 Code. `user` Below it nothing is compacted, and four characters count as one token. `assumed`
- D19: A context that is too long is compacted by Harness itself with a small model, split by topic, with the last topic in most detail and short mentions of the others, by the rules in R7, R19 and R20. It happens on the message that needs it, visibly, and the result can be read. `user` While a session runs, the agent compacts its own window as before. `assumed`
- D20: The look-up tools are built together with the context, because a summary is only safe when the agent can look up the rest. `user`
- D21: The context is text in front of the user's message, not a session with a history written by Harness. The Agent SDK has no documented way to make one. A `SessionStore` could hand it a transcript, but that is marked alpha, the format of its entries is internal to the CLI, and it would help Claude Code only, while text works with every agent. `code`
- D14: The agent starts when the user types, because starting takes time. Asked about new threads; applied to old ones too, where the first answer was "on send". `user`
- D15: A cleared conversation is out of the agent's reach, by context and by search. `user`
- D16: A second start gives a second full window, built last. Both live in one process, so that they share one server and one store. `user`, one process `code`
- D17: A streamed reply is a collection of pieces, not one record that is rewritten, so it leaves no old versions. `user` Only a tool call and a plan rewrite their record, when their state changes. `code`
- D18: The app makes the `uuid` of a message, not the server, because it must be in the database before the message leaves. `code`

## Out of scope

- Codex and Gemini themselves; the provider interface gets what they need.
- Searching conversations as a user, cleaning up, export, encryption, sync to another computer.
- Editing or rewinding messages, two agents or two windows in one thread at the same time.

## Stages

1. [Own copy](stages/01-own-copy.md): restart Harness, click a thread, read it with no agent running, go on.
2. [One store](stages/02-one-store.md): `threads.json` is gone, and a removed thread leaves nothing on disk.
3. [Context](stages/03-context.md): the agent has lost the conversation and still knows it.
4. [Switch agents](stages/04-switch.md): change the agent in the picker and go on in the same thread.
5. [Look up](stages/05-look-up.md): the agent finds a detail that was left out.
6. [Second window](stages/06-second-window.md): two windows on the same threads. Plays the Goal.
7. [Topics](stages/07-topics.md): a conversation that is too long arrives compacted by topic, and the user can read how.

Order: 3 and 5 together, then 7, 4 and 6.

## Open questions

- Settled in stage 1: Claude Code's stored copy contains the mark after Stop, a kill and background work, and 10,000 entries load in about 120 ms, so they are loaded at once. By reading the code, an automatic compaction followed by a crash is not taken for a foreign message, unless the crash comes within the second before the new mark is saved.
- Settled for stage 3 by a probe: Claude Code still runs a slash command that comes after a context block in the same message, so both go out together.
