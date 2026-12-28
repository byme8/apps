import { memo, type MouseEvent, type RefObject, useEffect, useState } from "react";

import { useListItem, useSeen } from "../link/store";
import { provide } from "../shell/keys";
import type { Point } from "../ui/menu";
import { focusOn } from "../ui/place";
import { currentOf, keyOfThread, setSpot, useCursor } from "./cursor";
import { Dragging } from "./drag/Dragging";
import { FolderMenu } from "./FolderMenu";
import { rowOf, useFollowing } from "./following";
import { GroupMenu } from "./groups/GroupMenu";
import { GroupRow } from "./groups/GroupRow";
import { pressInList, settleCurrent } from "./listKeys";
import { isSearching } from "./search/typed";
import { SectionRow } from "./SectionRow";
import { SettledRow } from "./settled/SettledRow";
import { ThreadMenu } from "./ThreadMenu";
import { ThreadRow } from "./ThreadRow";

const MENU_INSET = 18;

const TREE = "min-h-0 flex-1 overflow-y-auto overscroll-contain px-2 pb-2 [overflow-anchor:none]";

type RowProps = { id: string; isCurrent: boolean; isFound: boolean; isOpen: boolean };

const Row = memo(function Row({ id, ...look }: RowProps) {
  const { isCurrent } = look;
  const item = useListItem(id);

  if (item?.kind === "section") {
    return <SectionRow id={id} isCurrent={isCurrent} item={item} />;
  }

  if (item?.kind === "group") {
    return <GroupRow id={id} isCurrent={isCurrent} item={item} />;
  }

  if (item?.placed.isSettled) {
    return <SettledRow item={item} {...look} />;
  }

  return item && <ThreadRow item={item} {...look} />;
});

type Opened = { key: string; at: Point };

function RowMenu({ opened, onClose }: { opened: Opened; onClose: () => void }) {
  const item = useListItem(opened.key);

  if (item?.kind === "section") {
    return <FolderMenu at={opened.at} item={item} onClose={onClose} />;
  }

  if (item?.kind === "group") {
    return <GroupMenu at={opened.at} item={item} onClose={onClose} />;
  }

  return item?.kind === "thread" && <ThreadMenu at={opened.at} onClose={onClose} thread={item} />;
}

function useCurrent(): string | null {
  const spot = useCursor((cursor) => cursor.spot);

  return useSeen((seen) => currentOf(seen, spot));
}

function useRowMenu(tree: RefObject<HTMLDivElement | null>) {
  const [opened, setOpened] = useState<Opened | null>(null);

  const openByKey = (key: string): void => {
    const row = rowOf(tree.current, key);

    row?.scrollIntoView({ block: "nearest" });

    const place = row?.getBoundingClientRect();

    setOpened(place ? { key, at: { x: place.left + MENU_INSET, y: place.bottom } } : null);
  };

  const openByMouse = ({ target, clientX, clientY }: MouseEvent): void => {
    const row = (target as Element).closest<HTMLElement>("[data-row]");
    const key = row?.dataset.row;

    if (key !== undefined) {
      setSpot(key);
      focusOn(row);
      setOpened({ key, at: { x: clientX, y: clientY } });
    }
  };

  return { opened, openByKey, openByMouse, close: () => setOpened(null) };
}

export function List({ keys }: { keys: readonly string[] }) {
  const current = useCurrent();
  const open = useSeen(({ scope }) => scope && keyOfThread(scope.thread));
  const isSettled = useSeen(({ finding }) => finding.isSettled);
  const hasFound = useSeen(isSearching);
  const { tree, inside } = useFollowing(current);
  const { opened, openByKey, openByMouse, close } = useRowMenu(tree);

  useEffect(() => provide("settle", settleCurrent), []);

  return (
    <Dragging>
      <div
        aria-label={isSettled ? "Settled threads" : "Threads"}
        className={TREE}
        onContextMenu={openByMouse}
        onKeyDown={(event) => !opened && pressInList(event, openByKey)}
        ref={tree}
        role="tree"
        {...inside}
      >
        {keys.map((key) => (
          <Row
            id={key}
            isCurrent={key === current}
            isFound={hasFound && key === current}
            isOpen={key === open}
            key={key}
          />
        ))}
      </div>
      {opened && <RowMenu onClose={close} opened={opened} />}
    </Dragging>
  );
}
