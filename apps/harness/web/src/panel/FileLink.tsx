import { cn } from "@nobs/ui-kit-web/cn";
import { usePress } from "@nobs/ui-kit-web/press";
import type { KeyboardEvent, MouseEvent, PointerEvent, ReactNode } from "react";

import { showFile } from "./open";

const LINK = [
  "cursor-pointer rounded-sm outline-none hover:text-foreground hover:underline",
  "focus-visible:text-foreground focus-visible:ring-2 focus-visible:ring-ring",
  "focus-visible:ring-inset",
].join(" ");

type FileLinkProps = { path: string; children: ReactNode; className?: string };

export function FileLink({ path, children, className }: FileLinkProps) {
  const { onClick, onKeyDown, onPointerDown } = usePress(() => showFile(path));

  return (
    <span
      className={cn(LINK, className)}
      data-file={path}
      onClick={(event: MouseEvent) => {
        event.stopPropagation();
        onClick(event);
      }}
      onKeyDown={(event: KeyboardEvent) => {
        if (event.key === "Enter" || event.key === " ") {
          event.stopPropagation();
          onKeyDown(event);
        }
      }}
      onPointerDown={(event: PointerEvent) => {
        event.stopPropagation();
        onPointerDown(event);
      }}
      role="link"
      tabIndex={0}
    >
      {children}
    </span>
  );
}
