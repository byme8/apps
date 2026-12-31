import { cn } from "@nobs/ui-kit-web/cn";

import type { CommandNode } from "./tree";
import { BESIDE_SIGN, CODE, Line } from "./Line";

type CommandProps = { node: CommandNode; isWhole: boolean; until: number | null };

function Exit({ code, isBad }: { code: number; isBad: boolean }) {
  return (
    <span
      className={cn(
        "shrink-0 text-detail",
        isBad ? "text-destructive-foreground" : "text-muted-foreground",
      )}
    >
      exit {code}
    </span>
  );
}

export function CommandLine({ node: { item, state }, isWhole, until }: CommandProps) {
  const { text, line, started, ended } = item;
  const isBad = state === "failed";
  const wraps = isWhole || isBad;
  const passed = until === null ? null : Math.max(until - started, 0);

  return (
    <>
      <Line
        aside={ended && ended.code !== 0 && <Exit code={ended.code} isBad={isBad} />}
        detail={wraps ? null : line}
        isCode
        ms={ended?.ms ?? passed}
        name={text}
        state={state}
        wraps={wraps}
      />
      {wraps && line && (
        <p
          className={cn(
            "readable whitespace-pre-wrap wrap-anywhere pb-0.5 text-muted-foreground",
            BESIDE_SIGN,
            CODE,
          )}
        >
          {line}
        </p>
      )}
    </>
  );
}
