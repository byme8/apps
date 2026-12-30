import { useSeen } from "../link/store";
import type { Row } from "../link/types";
import { showContext, useSidePanel } from "../panel/open";
import { Divider } from "./Divider";

type Compaction = Extract<Row, { kind: "compaction" }>;

function useIsShown(entry: number): boolean {
  const shown = useSidePanel()?.shown;
  const run = useSeen(({ scope }) => scope?.subAgent ?? null);

  return shown?.kind === "context" && shown.entry === entry && shown.scope.subAgent === run;
}

export function CompactionRow({ entry, row }: { entry: number; row: Compaction }) {
  const isOpen = useIsShown(entry);
  const opens = { isOpen, tip: "Show the compacted context", onPress: () => showContext(entry) };

  return <Divider of="compaction" opens={row.summary ? opens : undefined} text={row.line} />;
}
