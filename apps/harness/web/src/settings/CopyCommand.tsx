import { Button } from "@nobs/ui-kit-web/button";
import { useEffect, useState } from "react";

import { intendFurther } from "../link/further";

const COPIED_MS = 1500;

const CODE = [
  "readable min-w-0 flex-1 break-words rounded-md bg-muted px-3 py-1.5",
  "font-mono text-[12.5px]/4.5",
].join(" ");

export function CopyCommand({ command, name }: { command: string; name: string }) {
  const [copies, setCopies] = useState(0);
  const shown = copies > 0 ? "Copied" : "Copy";

  useEffect(() => {
    const forget = copies > 0 ? setTimeout(() => setCopies(0), COPIED_MS) : undefined;

    return () => clearTimeout(forget);
  }, [copies]);

  const copy = (): void => {
    intendFurther({ kind: "copyText", text: command });
    setCopies((before) => before + 1);
  };

  return (
    <div className="flex items-center gap-2 pt-1">
      <code className={CODE}>{command}</code>
      <Button
        aria-label={`${shown} the command for ${name}`}
        className="h-7 min-w-16 text-sm"
        onClick={copy}
      >
        {shown}
      </Button>
    </div>
  );
}
