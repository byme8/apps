import { cn } from "@nobs/ui-kit-web/cn";
import { LogDetails } from "@nobs/ui-kit-web/log-row";
import type { ReactNode } from "react";

import { CodeText } from "../../code/CodeText";
import { FileLink } from "../../panel/FileLink";

const DETAIL = "readable font-mono text-detail whitespace-pre-wrap wrap-anywhere";

type PathProps = { path: string; isLink: boolean };
type FrameProps = { paths: string[]; areLinks: boolean; children?: ReactNode };

export function FilePath({ path, isLink }: PathProps) {
  const at = path.lastIndexOf("/") + 1;

  const parts = (
    <>
      <span className="text-muted-foreground">{path.slice(0, at)}</span>
      {path.slice(at)}
    </>
  );

  return (
    <div className={cn(DETAIL, "text-foreground")}>
      {isLink ? <FileLink path={path}>{parts}</FileLink> : parts}
    </div>
  );
}

export function FileFrame({ paths, areLinks, children }: FrameProps) {
  return (
    <div className="overflow-hidden rounded-md border border-border/70 bg-muted/45">
      <div className="flex flex-col gap-1 px-2.5 py-1.5">
        {paths.map((path) => (
          <FilePath isLink={areLinks} key={path} path={path} />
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
    <LogDetails
      className={cn(DETAIL, language ? "text-foreground/90" : "text-muted-foreground")}
      label={label}
    >
      <CodeText text={text} {...(language ? { language } : {})} />
    </LogDetails>
  );
}
