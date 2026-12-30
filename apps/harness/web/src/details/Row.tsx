import { cn } from "@nobs/ui-kit-web/cn";
import type { ReactNode } from "react";

import { NAME, PRESSED, ROW } from "./rows";

type RowProps = {
  icon: ReactNode;
  children: string;
  aside?: ReactNode;
  label?: string;
  tip?: string | undefined;
  onPress?: (() => void) | undefined;
};

export function Row({ icon, children, aside, label = children, tip, onPress }: RowProps) {
  const inside = (
    <>
      {icon}
      <span className={NAME}>{children}</span>
      {aside}
    </>
  );

  if (!onPress) {
    return (
      <div className={ROW} data-tip={tip}>
        {inside}
      </div>
    );
  }

  return (
    <button
      aria-label={label}
      className={cn(ROW, PRESSED)}
      data-tip={tip}
      onClick={onPress}
      type="button"
    >
      {inside}
    </button>
  );
}
