# Stage 02 — One store

status: pending

Needs both stages of `specs/forget-history/` in `rust_database`.

## Scope

R13 to R15, R18 for the whole store; D6, D7.

## Files

- `Cargo.toml`: `rust_database` without its default features.
- `src/store/`: `Saved` is read from and written to `app`, `groups` and `threads`; `writer.rs`, `repair.rs` and the JSON side of `record.rs` go.
- `src/store/removal.rs` (new): marking, deleting in batches, forgetting, shrinking.
- `src/state_file.rs`: only what setting a file aside and private folders need.
- `src/ui/close_dialog.rs`: the text of the removal.

## Steps

1. Keep `Saved` in memory as the window's view and write what changed, record by record, not the whole copy.
2. Delete `threads.json` and its set-aside copies once the database is open and has been written to. Nothing is moved over (D7). Pictures no longer referred to go with the normal sweep, which does not run while a set-aside `harness.db` exists or the database is off.
3. Thread and group ids: a new thread needs its id at once, on the window's thread. Keep the counter in memory and in `app`, and always `insert` with that id. Empty drafts are not stored, as today.
4. Remove: mark the thread `removed` in one transaction, so that it is gone from the list, then delete its records in batches of at most 1,000, its picture files last. At the start, finish what is marked. Nothing else is deleted: a thread's record and its first entry are written together, so no entry is without a thread.
5. The dialog says that the conversation is erased for good. It names no agent's copy, as that may be gone.
6. Forget history after each removal and whenever 32 MB have been written since the last time. At the start, call it always: it also finishes one that was interrupted.
7. Shrink after a removal once nothing has been written for ten seconds, or at the next start; also when more than half of the file is free. During a run it stops for anything that waits, and quitting leaves it to the next start but still saves the waiting changes. At a start it runs before any conversation is read and stops only for quitting; changes and clicks wait.
8. The files of the database and its lock are readable by the user only, as `threads.json` is.

## Demo

Start the new version: `threads.json` is gone and the list is empty. Make groups, threads, tabs and unsent text, restart, and all are back. Remove a thread with a word that appears nowhere else, quit, start again, and search the data folder for that word.

## Exit criteria

- R13 holds: after the removal and a restart at the latest, `rg -a <word> ~/.apps/harness` finds nothing.
- R14 holds: `kill -9` right after Remove; after the start the thread is not listed and its records are gone.
- R15 holds: list, groups, collapsed folders, tabs, width, send modes and unsent text survive a restart and a `kill -9`.
- R18 holds: read-only folder, full disk and a newer version each have their note and lose nothing that was saved.
- With a database of 2 GB, a start after `kill -9` shows the list, and a removal and the shrink after it finish; the times are written down here, and the window answers all the time.
  - 23 December, optimised build, 2 GB in entries of 60 KB: window 215 ms, list 1.5 s after `kill -9`; removal 0.28 s for 52 MB, about 11 s for 100,000 small entries; shrink 7.2 s in a run, 9.0 s with the rest at a start; longest gap between frames 83 ms.
  - The same with a million entries of 1 KB: list 4.1 s; removal of 25,000 entries 6.2 s; shrink 47 s, in a run and at a start; longest gap between frames 95 ms.
- An hour of streaming with the fake agent leaves a file of at most twice its living data plus 100 MB.
- `cargo tree -p aharness` finds no `rustls`.
