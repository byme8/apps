import { cn } from "@nobs/ui-kit-web/cn";
import { BanIcon } from "lucide-react";

import { wordsFor } from "./reasons";
import type { LogNode, RefusalNode } from "./tree";
import { BESIDE_SIGN, CODE, LINE } from "./Line";

const ENOUGH_TO_KNOW = 200;
const TEXT = "readable min-w-0 whitespace-pre-wrap wrap-anywhere";

export function Log({ node, isWhole }: { node: LogNode; isWhole: boolean }) {
  const { text } = node.item;

  return (
    <p className={cn(BESIDE_SIGN, "py-0.5 text-muted-foreground text-small")}>
      <span className={isWhole ? TEXT : "readable block truncate"}>{text}</span>
    </p>
  );
}

function isMissingIn(report: string | null, text: string): boolean {
  return report !== null && !report.includes(text.slice(0, ENOUGH_TO_KNOW));
}

type RefusalProps = { node: RefusalNode; isWhole: boolean; report: string | null };

export function Refusal({ node: { item }, isWhole, report }: RefusalProps) {
  const { words, forAgent } = wordsFor(item.reason);

  return (
    <div>
      <div className={cn(LINE, "items-start py-0.5")}>
        <span className="flex size-4 shrink-0 items-center justify-center">
          <BanIcon aria-hidden className="size-3.5 text-destructive-foreground" />
        </span>
        <span className="sr-only">refused</span>
        <span className={cn(TEXT, CODE, "flex-1")}>{item.what}</span>
        <span className="shrink-0 text-destructive-foreground">Refused</span>
      </div>
      <p className={cn(TEXT, BESIDE_SIGN, "text-muted-foreground text-small")}>{words}</p>
      {isWhole && forAgent !== null && isMissingIn(report, forAgent) && (
        <p className={cn(TEXT, BESIDE_SIGN, CODE, "py-0.5 text-muted-foreground")}>
          Told the agent: {forAgent}
        </p>
      )}
    </div>
  );
}

export function Fault({ text }: { text: string }) {
  return (
    <p className={cn(TEXT, CODE, "max-h-40 overflow-y-auto py-0.5 text-destructive-foreground")}>
      {text}
    </p>
  );
}

export function Gathered({ text }: { text: string }) {
  return <p className={cn(BESIDE_SIGN, "py-0.5 text-muted-foreground text-small")}>{text}</p>;
}
