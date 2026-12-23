# Stage 01 — Own copy

status: pending

## Scope

R1 to R5, R12, R16 (the first window comes to the front), R18 for the new file; D1, D5, D8, D10, D11, D12, D14. A copy that is missing or differs shows today's "no longer has this conversation" until stage 3. `threads.json` stays in use until stage 2; the one thread in it has no copy here and stays empty.

## Files

- `Cargo.toml` of the workspace and of Harness: `rust_database` by path. The TLS library is linked until stage 2 of the database spec exists.
- `deny.toml`, `about.toml`: accept the private crate.
- `src/store/conversation/` (new): stored types for entries, pieces, pictures, sessions and offers, their conversion from and to `thread::transcript`, load and save.
- `src/store/database.rs` (new): opens the file, one thread that does all calls.
- `src/store/mod.rs`, `src/main.rs`: the lock before the database; a second start asks the first process and ends.
- `src/thread/transcript/`: build from stored entries; say which entries changed or went since a revision.
- `src/thread/{opening,state,mod,incoming,queue,steering}.rs`: typing starts a Closed thread; a message can wait in Loading; `replay` goes.
- `src/ui/pane/{mod,opening,messages,options_bar,composer}.rs`, `src/ui/shell/{threads,idle,saving,connect,quit}.rs`.
- `src/server/{command,wire,event}.rs`, `server/src/{protocol,sessions}.ts`, `server/src/providers/provider.ts`, both providers: `resume` with mark and sent ids and without a replay; the mark whenever it moves. `PROTOCOL_VERSION` rises.

## Steps

1. Stored types first, each with `Layout` and version 1. The text of a reply or thought is a row of pieces that are only ever added: each save inserts one piece with what arrived since the last save, and loading joins them in order. Nothing already saved is rewritten while a reply grows. A content too large for one record, such as a diff with two whole files, is split into pieces of at most 512 KiB.
2. All database calls run on the one store thread; the window never waits for them. Opening a thread shows an empty pane until its entries arrive.
3. Save by the revision of the transcript: collect changed and withdrawn entries, one transaction per second at most (R3).
4. Use `Entry::key` as position. After loading, the counter continues above the highest one ever used, withdrawn ones included, so the thread's record keeps it.
5. Mark and seen move together, whenever the agent's copy grows: at a turn's end, after a failed turn whose message was taken, and with updates while Idle. Moving only the mark would send an agent its own replies as context later.
6. Compare in the provider, before the CLI starts. The answer names which of the sent ids are in the copy: this replaces `last_said` for steered messages after a crash.
7. A message in Loading: Stop, queueing, quitting and removing treat the thread as Working (R12). If the agent does not open, the entry is withdrawn and the text goes back, as `Outcome::GiveBack` does. The entry is stored as "not delivered" until the agent has taken it (R4).
8. Typing starts the agent once; deleting the text again does not stop it. Restored unsent text, a pasted citation and focus alone start nothing; a pasted text or picture counts as typing.
9. `Pane` is dropped when a thread is idle and out of sight. Save before that, and do not lose an update that arrives in between.
10. Offers are stored per harness and folder, as commands and settings depend on the folder. A folder without one uses the harness's newest offer from elsewhere, without its commands. Without any offer the options bar says "Default" until the agent runs.
11. Picked options are applied at the start by `restore`; one that is not offered any more is dropped with a note.
12. Pictures of sent messages are kept: `images::sweep` and `ImagesDone` must know `pictures`. No sweep while a set-aside database exists or the database could not be read.
13. Damaged means: redb reports corruption, or the file is no database. Busy, a newer schema, no space and no permission are not damage and leave the file alone.
14. The console needs a session to play a scenario: it starts the agent itself.
15. Snapshots and `src/e2e/` open threads that replay; their fixtures now fill the database.

## Demo

`bun tools/dev.ts run --fake`: hold a conversation with a diff, a command, a question and a picture; quit; start again; click the thread. It is all there, and the console shows no session. Type one letter: the session starts. Send, and it answers. Then the same with Claude Code, with the process list next to it.

## Exit criteria

- R1, R2: after a restart a click shows the conversation as it was. No agent process runs until something is typed, also in a new thread; the first keystroke starts exactly one.
- R3: `kill -9` in the middle of a reply loses at most the last second; the sent message is there.
- R4: a command that ran at the kill is shown as cancelled; a message that was waiting for the agent is back in the input.
- R5: the same session id goes on after a normal end, after Stop, after `kill -9` during a turn and after background work. A copy that was continued in a terminal is detected.
- A steered message the agent had read before a crash is not offered again.
- R12: with a start delayed to 20 seconds, Stop gives the message back, a second message queues, and quitting asks.
- Thread A on Bypass, thread B never changed: B shows "Default" and starts with the CLI's own mode.
- A reply that streams for a minute leaves one version of its entry and of each of its pieces, and comes back as the same text.
- An entry of 3 MB and a picture come back unchanged.
- R16: a second start brings the first window to the front. R18: a damaged `harness.db` is set aside and named in the note, and no picture is deleted; a file of a newer version is left alone.
- Typing stays smooth while a reply streams into a thread of 10,000 entries, and the load time of that thread is written down here: 110 to 122 ms from the click to the entries in the pane, in a release build (22 December); the first draw adds about 150 ms, whatever the length.
