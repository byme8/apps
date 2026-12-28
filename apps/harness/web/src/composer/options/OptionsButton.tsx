import { type ComponentProps, useState } from "react";

import { useSeen } from "../../link/store";
import type { Options } from "../../link/types";
import { focusField } from "../../requests/focus";
import { PickingPopover } from "../../ui/picking/popover";
import { partsOf } from "./lines";
import { OptionsPicker } from "./OptionsPicker";

const CONTROL = [
  "flex h-7 max-w-65 min-w-0 cursor-pointer items-center gap-1.5 rounded-[var(--radius-button)]",
  "px-2 text-foreground/80 text-sm outline-none hover:bg-accent hover:text-foreground",
  "focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
  "data-popup-open:bg-accent data-popup-open:text-foreground",
  "disabled:pointer-events-none disabled:opacity-64",
].join(" ");

function isOffer({ own, others }: Options): boolean {
  return own.length > 0 || others.length > 0;
}

function useOffered(options: Options, isOpen: boolean): Options {
  const [offered, setOffered] = useState(options);

  if (offered !== options && (isOffer(options) || !isOpen)) {
    setOffered(options);
  }

  return offered;
}

type ControlProps = ComponentProps<"button"> & { options: Options; isEnabled: boolean };

function Control({ options: { model, effort, about }, isEnabled, ...button }: ControlProps) {
  return (
    <button
      {...button}
      aria-label={effort ? `Options: ${model} ${effort}` : `Options: ${model}`}
      className={CONTROL}
      data-tip={isEnabled && about.length > 0 ? about.join("\n") : undefined}
      disabled={!isEnabled}
      type="button"
    >
      <span className="truncate">{model}</span>
      {effort && <span className="shrink-0 truncate text-muted-foreground">{effort}</span>}
    </button>
  );
}

export function OptionsButton({ options }: { options: Options }) {
  const thread = useSeen((seen) => seen.scope?.thread);
  const [opened, setOpened] = useState<number | null>(null);
  const isOpen = opened !== null && opened === thread;
  const offered = useOffered(options, isOpen);
  const { model, effort } = partsOf(offered.own);
  const hasColumns = model !== undefined || effort !== undefined || offered.others.length > 0;

  return (
    <div className="flex justify-end">
      <PickingPopover
        className={hasColumns ? "max-h-[calc(100vh-16px)] w-[min(508px,100vw-16px)]" : ""}
        isOpen={isOpen}
        label="Options"
        onGone={focusField}
        onOpen={(wanted) => setOpened(wanted ? (thread ?? null) : null)}
        trigger={<Control isEnabled={isOpen || isOffer(options)} options={options} />}
      >
        {opened !== null && <OptionsPicker options={offered} thread={opened} />}
      </PickingPopover>
    </div>
  );
}
