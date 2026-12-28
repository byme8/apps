import { ToolBody } from "../conversation/tools/ToolBody";
import type { Ask, Request } from "../link/types";

type PermissionProps = { request: Request; ask: Extract<Ask, { kind: "permission" }> };

const BODY = [
  "readable space-y-2.5 px-3 text-body outline-none",
  "focus-visible:outline-solid focus-visible:outline-2",
  "focus-visible:-outline-offset-2 focus-visible:outline-ring",
].join(" ");

export function Permission({ request: { entry, title }, ask: { question } }: PermissionProps) {
  return (
    <div aria-label={question} className={BODY} role="group" tabIndex={0}>
      <p className="text-[14px]/5">{question}</p>
      {title.trim() !== "" && <p className="whitespace-pre-wrap break-words">{title}</p>}
      {entry !== null && <ToolBody entry={entry} room="panel" />}
    </div>
  );
}
