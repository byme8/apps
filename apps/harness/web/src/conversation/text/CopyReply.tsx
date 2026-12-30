import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { CheckIcon, CopyIcon } from "lucide-react";
import { useEffect, useState } from "react";

const COPIED_FOR_MS = 1_500;

type CopyProps = { text: string; what: string; className?: string };

export function CopyReply({ text, what, className }: CopyProps) {
  const [copies, setCopies] = useState(0);
  const isCopied = copies > 0;
  const said = isCopied ? "Copied" : what;

  useEffect(() => {
    if (copies === 0) {
      return undefined;
    }

    const forget = setTimeout(() => setCopies(0), COPIED_FOR_MS);

    return () => clearTimeout(forget);
  }, [copies]);

  return (
    <Button
      aria-label={said}
      className={cn("size-6.5 p-0 sm:size-6.5", className)}
      onClick={() => {
        void navigator.clipboard.writeText(text).then(() => setCopies((last) => last + 1));
      }}
      title={said}
      variant="ghost"
    >
      {isCopied ? <CheckIcon className="size-3.5" /> : <CopyIcon className="size-3.5" />}
    </Button>
  );
}
