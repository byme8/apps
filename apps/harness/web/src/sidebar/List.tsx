import type { Point } from "@nobs/ui-kit-web/menu";
import { focusOn } from "@nobs/ui-kit-web/place";
import { memo, type MouseEvent, type RefObject, useEffect, useMemo, useState } from "react";

import { useListItem, useSeen } from "../link/store";
import { provide } from "../shell/keys";
import { currentOf, keyOfThread, setSpot, useCursor } from "./cursor";
import { Dragging } from "./drag/Dragging";
import { useDragged } from "./drag/dragged";
import { FolderMenu } from "./FolderMenu";
import { rowOf, useFollowing } from "./following";
import { GroupMenu } from "./groups/GroupMenu";
import { GroupRow } from "./groups/GroupRow";
import { pressInList, settleCurrent } from "./listKeys";
import { isSearching } from "./search/typed";
import { isRun, openRunIn } from "./runs/key";
import { RunRow } from "./runs/RunRow";
import { SectionRow } from "./SectionRow";
import type { Among } from "./row";
import { SettledRow } from "./settled/SettledRow";
import { ThreadMenu } from "./ThreadMenu";
import { ThreadRow } from "./ThreadRow";
import { drawnIn, layoutOf } from "./tree/layout";
import type { View } from "./tree/view";

const MENU_INSET = 18;

const TREE = "min-h-0 flex-1 overflow-y-auto overscroll-contain px-2 pb-2 [overflow-anchor:none]";

type RowProps = Among & { id: string; isCurrent: boolean; isFound: boolean; isOpen: boolean };

const Row = memo(function Row({ id, ...look }: RowProps) {
  const { isCurrent, at, count } = look;
  const head = { id, isCurrent, at, count };
  const item = useListItem(id);

  if (item?.kind === "section") {
    return <SectionRow item={item} {...head} />;
  }

  if (item?.kind === "group") {
    return <GroupRow item={item} {...head} />;
  }

  if (item?.kind === "run") {
    return <RunRow item={item} {...look} />;
  }

  if (item?.placed.isSettled) {
    return <SettledRow item={item} {...look} />;
  }

  return item && <ThreadRow item={item} {...look} />;
});

type RowsProps = { keys: readonly string[]; current: string | null; view: View };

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
    if (isRun(key)) {
      return;
    }

    const row = rowOf(tree.current, key);

    row?.scrollIntoView({ block: "nearest" });

    const place = row?.getBoundingClientRect();

    setOpened(place ? { key, at: { x: place.left + MENU_INSET, y: place.bottom } } : null);
  };

  const openByMouse = ({ target, clientX, clientY }: MouseEvent): void => {
    const row = (target as Element).closest<HTMLElement>("[data-row]");
    const key = row?.dataset.row;

    if (key !== undefined && !isRun(key)) {
      setSpot(key);
      focusOn(row);
      setOpened({ key, at: { x: clientX, y: clientY } });
    }
  };

  return { opened, openByKey, openByMouse, close: () => setOpened(null) };
}

function Rows({ keys, current, view }: RowsProps) {
  const items = useSeen((seen) => seen.listItems);

  const open = useSeen(({ scope, listItems }) => {
    return openRunIn(scope, listItems) ?? (scope && keyOfThread(scope.thread));
  });

  const hasFound = useSeen(isSearching);
  const dragged = useDragged(({ key }) => key);
  const laid = useMemo(() => layoutOf(keys, items), [keys, items]);

  return (
    <div className="relative" role="none" style={{ height: laid.height }}>
      {drawnIn(laid, view, [current, dragged]).map((place) => {
        const key = keys[place] ?? "";
        const among = laid.among[place];

        return (
          <div
            className="absolute inset-x-0"
            key={key}
            role="none"
            style={{ top: laid.tops[place] }}
          >
            <Row
              at={among?.at ?? 1}
              count={among?.of.count ?? 1}
              id={key}
              isCurrent={key === current}
              isFound={hasFound && key === current}
              isOpen={key === open}
            />
          </div>
        );
      })}
    </div>
  );
}

export function List({ keys }: { keys: readonly string[] }) {
  const current = useCurrent();
  const isSettled = useSeen(({ finding }) => finding.isSettled);
  const { tree, inside, view, look } = useFollowing(current);
  const { opened, openByKey, openByMouse, close } = useRowMenu(tree);

  useEffect(() => provide("settle", settleCurrent), []);

  return (
    <Dragging>
      <div
        aria-label={isSettled ? "Settled threads" : "Threads"}
        className={TREE}
        onContextMenu={openByMouse}
        onKeyDown={(event) => !opened && pressInList(event, openByKey)}
        onScroll={look}
        ref={tree}
        role="tree"
        {...inside}
      >
        <Rows current={current} keys={keys} view={view} />
      </div>
      {opened && <RowMenu onClose={close} opened={opened} />}
    </Dragging>
  );
}
