import { LogRow } from "@nobs/ui-kit-web/log-row";

import type { Run } from "../../link/types";
import { Glyph } from "./Glyph";

type RunProps = { run: Run; isOpen: boolean; onToggle: () => void };

export function RunRow({ run: { text, tool }, isOpen, onToggle }: RunProps) {
  return (
    <LogRow
      icon={<Glyph tool={tool} />}
      isOpen={isOpen}
      label={text}
      name={text}
      onPress={onToggle}
    />
  );
}
