import type { ReactNode } from "react";

import { CodeText } from "../../code/CodeText";

const FRAME = "overflow-hidden rounded-lg border border-border bg-popover text-small";

export function Command({ command, children }: { command: string; children?: ReactNode }) {
  return (
    <div className={FRAME}>
      <div className="flex items-start gap-2 bg-foreground/5 px-3 py-1.5 font-mono">
        <span aria-hidden className="text-muted-foreground">
          $
        </span>
        <code className="readable min-w-0 flex-1 whitespace-pre-wrap wrap-anywhere">
          <CodeText language="bash" text={command} />
        </code>
      </div>
      {children && (
        <div className="flex flex-col gap-2 border-border border-t px-3 py-1.5">{children}</div>
      )}
    </div>
  );
}
