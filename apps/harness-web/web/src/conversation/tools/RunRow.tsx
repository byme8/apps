import type { Run } from "../../link/types";
import { Glyph } from "./Glyph";
import { WorkLogRow } from "./Lines";

type RunProps = { run: Run; isOpen: boolean; onToggle: () => void };

export function RunRow({ run: { text, tool }, isOpen, onToggle }: RunProps) {
  return (
    <WorkLogRow
      icon={<Glyph tool={tool} />}
      isOpen={isOpen}
      label={text}
      name={text}
      onPress={onToggle}
    />
  );
}
