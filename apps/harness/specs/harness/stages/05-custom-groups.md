# Stage 05 — Custom groups

status: passed

## Scope

Groups the user names: R13; D10.

## Files

- `src/store/groups.rs`; `src/store/record.rs` gains groups and a thread's optional group id, `src/store/repair.rs` puts wrong ones right.
- `src/ui/sidebar/{model,row,menu,asking,name_dialog,keys}.rs`, `src/ui/shell/sidebar_events.rs`.
- `docs/ui-ux.md` section 6, "Thread sidebar".

## Steps

1. A group has an id, a name and a position. Names are trimmed and not empty; two groups may not share a name, ignoring case.
2. Custom groups come first, in the user's order, then folder groups by latest activity. An empty custom group stays; an empty folder group disappears.
3. A thread's menu has Move to: every custom group, New group…, and Folder group when it is in a custom one. New group… creates the group and moves the thread in one step.
4. A thread in a custom group shows its folder's name as dim detail, since the header no longer says it.
5. A custom group's menu has Rename, Move up, Move down and Delete. Delete needs no confirmation: R13 returns the threads to their folder groups.
6. Every group can be collapsed, and that is saved. A collapsed group shows the strongest state mark among its threads: waiting, then failed, then working, then finished.
7. Files written by stage 4 have no groups and must still load.

## Demo

Move a thread from each of two folders into a new group "Release", rename it, collapse it while one of its threads is waiting, and see the mark on the header. Restart: the same. Delete it: both threads are back under their folders.

## Exit criteria

- R13 holds: no thread is listed twice or missing after any sequence of move, rename and delete.
- A name that is empty or taken is refused with a message in the field.
- Deleting a group removes no thread and stops no running turn.
- A `threads.json` from stage 4 loads with all its threads.
