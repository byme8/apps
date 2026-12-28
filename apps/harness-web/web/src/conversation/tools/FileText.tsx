import type { ReactNode } from "react";

import { CodeText } from "../../code/CodeText";
import { cn } from "../../ui/cn";
import { WorkLogDetails } from "./Lines";

const DETAIL = "readable font-mono text-detail whitespace-pre-wrap wrap-anywhere";

export function FilePath({ path }: { path: string }) {
  const at = path.lastIndexOf("/") + 1;

  return (
    <div className={cn(DETAIL, "text-foreground")}>
      <span className="text-muted-foreground">{path.slice(0, at)}</span>
      {path.slice(at)}
    </div>
  );
}

export function FileFrame({ paths, children }: { paths: string[]; children?: ReactNode }) {
  return (
    <div className="overflow-hidden rounded-md border border-border/70 bg-muted/45">
      <div className="flex flex-col gap-1 px-2.5 py-1.5">
        {paths.map((path) => (
          <FilePath key={path} path={path} />
        ))}
      </div>
      {children && (
        <div className="flex flex-col gap-2 border-border/70 border-t px-2.5 py-1.5">
          {children}
        </div>
      )}
    </div>
  );
}

type TextProps = { text: string; language?: string | undefined; label?: string };

export function FileText({ text, language, label = "Output" }: TextProps) {
  return (
    <WorkLogDetails
      className={cn(DETAIL, language ? "text-foreground/90" : "text-muted-foreground")}
      label={label}
    >
      <CodeText text={text} {...(language ? { language } : {})} />
    </WorkLogDetails>
  );
}
