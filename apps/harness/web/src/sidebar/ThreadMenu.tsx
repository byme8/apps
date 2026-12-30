import { MenuAt, MenuItem, type Point } from "@nobs/ui-kit-web/menu";

import { intend } from "../link/store";
import type { Head, ThreadItem } from "../link/types";
import { goBack } from "../shell/places";
import { fold, remove, startAt } from "./acts";
import { STILL_ACTIVE } from "./StateSlot";
import { MoveMenu } from "./tree/MoveMenu";
import { RefusedItem } from "./tree/RefusedItem";

type Shown = { id: number; thread: ThreadItem | Head };

type ThreadMenuProps = {
  at: Point;
  isModal?: boolean;
  onClose: () => void;
  thread: ThreadItem | Head;
};

function Rename({ id }: { id: number }) {
  return <MenuItem onClick={() => intend({ kind: "rename", thread: id })}>Rename…</MenuItem>;
}

function CopySession({ id, thread: { hasSession } }: Shown) {
  return (
    <MenuItem disabled={!hasSession} onClick={() => intend({ kind: "copySession", thread: id })}>
      Copy session id
    </MenuItem>
  );
}

function Remove({ id, thread: { asksBeforeRemoval, isDraft } }: Shown) {
  const does = isDraft ? "Discard draft" : "Remove";

  return (
    <MenuItem isDestructive onClick={() => remove(id)}>
      {asksBeforeRemoval ? `${does}…` : does}
    </MenuItem>
  );
}

function OfDraft(shown: Shown) {
  return (
    <>
      <Rename id={shown.id} />
      <MoveMenu placed={shown.thread.placed} thread={shown.id} />
      <Remove {...shown} />
    </>
  );
}

function OfSettled(shown: Shown) {
  const { id } = shown;

  return (
    <>
      <MenuItem onClick={() => intend({ kind: "bringBack", thread: id })}>Bring back</MenuItem>
      <Rename id={id} />
      <CopySession {...shown} />
      <Remove {...shown} />
    </>
  );
}

function OfThread(shown: Shown) {
  const { id } = shown;
  const { placed } = shown.thread;
  const settle = placed.asksToSettle ? "Settle…" : "Settle";

  return (
    <>
      {placed.below > 0 && (
        <MenuItem onClick={() => fold(id, !placed.isFolded)}>
          {placed.isFolded ? "Unfold" : "Fold"}
        </MenuItem>
      )}
      <MenuItem onClick={() => startAt({ kind: "newUnder", thread: id })}>
        New thread under this one
      </MenuItem>
      <Rename id={id} />
      <MoveMenu placed={placed} thread={id} />
      {placed.canSettle ? (
        <MenuItem onClick={() => intend({ kind: "settle", thread: id })}>{settle}</MenuItem>
      ) : (
        <RefusedItem why={STILL_ACTIVE}>{settle}</RefusedItem>
      )}
      <CopySession {...shown} />
      <Remove {...shown} />
    </>
  );
}

function Items(shown: Shown) {
  const { isDraft, placed } = shown.thread;

  if (placed.isSettled) {
    return <OfSettled {...shown} />;
  }

  return isDraft ? <OfDraft {...shown} /> : <OfThread {...shown} />;
}

export function ThreadMenu({ at, isModal = true, onClose, thread }: ThreadMenuProps) {
  return (
    <MenuAt
      at={at}
      isModal={isModal}
      label={`Actions for “${thread.title}”`}
      onClose={onClose}
      onGone={goBack}
    >
      <Items id={"thread" in thread ? thread.thread : thread.id} thread={thread} />
    </MenuAt>
  );
}
