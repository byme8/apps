import { Divider } from "../Divider";
import { type Compaction, toggle, useIsOpen } from "./open";

export function CompactionRow({ entry, row }: { entry: number; row: Compaction }) {
  const isOpen = useIsOpen(entry);
  const tip = isOpen ? "Close the compacted context" : "Show the compacted context";
  const opens = { isOpen, tip, onPress: () => toggle(entry) };

  return <Divider of="compaction" opens={row.summary ? opens : undefined} text={row.line} />;
}
