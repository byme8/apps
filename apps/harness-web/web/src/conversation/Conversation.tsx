import { LegendList } from "@legendapp/list/react";
import { useEffect, useMemo, useState } from "react";

import { Citing } from "../cite/Citing";
import { useBoxHeight } from "../composer/height";
import { keyOf } from "../link/scope";
import { useScope, useSeen } from "../link/store";
import { ActivityLine } from "./ActivityLine";
import { useAnchor } from "./anchor";
import { CopyMenu } from "./CopyMenu";
import { EntryRow } from "./EntryRow";
import { useBodiesOfOpened, useFolds, useSwitches, visible } from "./folds";
import { holdList, scrolled, useEndKept, useFollowing, useIsFollowing } from "./following";
import { EnlargedPicture } from "./images/Enlarged";
import { NoMessages } from "./NoMessages";
import { startOf } from "./places";
import { followTakeAll } from "./select/all";
import { holdSelection } from "./select/hold";
import { followDiff } from "./select/inDiff";
import { useKeptKeys } from "./select/keep";
import { followSelection } from "./select/text";
import { followTyping, lastField } from "./select/typing";
import { copiesLater } from "./select/whole";

const USUAL_HEIGHT = 72;
const AHEAD = 800;
const KEEP_PLACE = { size: true, data: true };
const STYLE = { height: "100%" };
const ROOM_BELOW = 20;

function draw({ item, index, data }: { item: number; index: number; data: readonly number[] }) {
  return <EntryRow before={data[index - 1]} entry={item} />;
}

function kindOf(entry: number): string | undefined {
  return useSeen.getState().rows.get(entry)?.kind;
}

function useListeners(): void {
  useBodiesOfOpened();
  useSwitches();
  useFollowing();
  useEffect(followDiff, []);
  useEffect(holdSelection, []);
  useEffect(() => followSelection(copiesLater), []);
  useEffect(() => followTakeAll(lastField), []);
  useEffect(followTyping, []);
}

function useVisible(): readonly number[] {
  const order = useSeen((seen) => seen.order);
  const shape = useSeen((seen) => seen.shape);
  const scope = useSeen((seen) => seen.scope);
  const folds = useFolds();

  return useMemo(() => visible({ order, shape, scope }, folds), [folds, order, scope, shape]);
}

function Entries() {
  const scope = useScope();
  const shown = useVisible();
  const kept = useKeptKeys(shown);
  const isFollowing = useIsFollowing();
  const paddingBottom = ROOM_BELOW + useBoxHeight();
  const anchor = useAnchor(scope, shown);
  const [start] = useState(() => startOf(scope, shown));

  useEndKept(shown);

  return (
    <LegendList
      alignItemsAtEnd={false}
      alwaysRender={kept}
      contentContainerStyle={{ paddingBottom }}
      data={shown}
      drawDistance={AHEAD}
      estimatedItemSize={USUAL_HEIGHT}
      getItemType={kindOf}
      keyExtractor={String}
      ListFooterComponent={ActivityLine}
      maintainScrollAtEnd={isFollowing}
      maintainVisibleContentPosition={KEEP_PLACE}
      onScroll={scrolled}
      ref={holdList}
      renderItem={draw}
      style={STYLE}
      {...anchor}
      {...start}
    />
  );
}

function Nothing() {
  const head = useSeen((seen) => seen.head);
  const isEmpty = useSeen((seen) => seen.order.length === 0);
  const { phase, trouble } = useSeen(({ standing }) => standing);
  const isOwn = useScope()?.subAgent === null;

  if (!head || !isOwn || head.isDraft || !isEmpty || trouble) {
    return null;
  }

  return phase === "loading" ? null : <NoMessages />;
}

export function Conversation() {
  const scope = useScope();

  useListeners();

  return (
    <>
      <CopyMenu>
        <div className="relative min-h-0 flex-1" data-testid="conversation">
          <Entries key={scope ? keyOf(scope) : ""} />
          <Nothing />
        </div>
      </CopyMenu>
      <Citing />
      <EnlargedPicture key={scope ? keyOf(scope) : ""} />
    </>
  );
}
