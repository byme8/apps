import type { AgentLook } from "../link/types";

type AgentIconProps = { colour: string; icon: NonNullable<AgentLook["icon"]> };

export function AgentIcon({ colour, icon }: AgentIconProps) {
  return (
    <span aria-hidden className="inline-flex size-5 shrink-0 items-center justify-center">
      <svg className="size-4" fill={colour || "currentColor"} viewBox={icon.viewBox}>
        <path d={icon.path} />
      </svg>
    </span>
  );
}
