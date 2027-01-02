import { PickingPopover } from "@nobs/ui-kit-web/popover";
import { type ComponentProps, useState } from "react";

import { useBoxThread } from "../../link/box";
import { useSeen } from "../../link/store";
import type { Options } from "../../link/types";
import { focusField } from "../../requests/focus";
import { currentName, hasColumnsIn } from "./lines";
import { OptionsPicker } from "./OptionsPicker";
import { SEARCH } from "./picking";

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

function Later({ options: { own } }: { options: Options }) {
  const later = own.filter(({ running }) => running !== null);

  return (
    <span className="min-w-0 truncate text-warning text-xs" role="status">
      {later.length > 0 && `${later.map(currentName).join(", ")} from the next turn`}
    </span>
  );
}

export function OptionsButton({ options }: { options: Options }) {
  const thread = useBoxThread();
  const isAsked = useSeen(({ dialog, device }) => dialog !== null || device !== null);
  const [opened, setOpened] = useState<number | null>(null);

  if (isAsked && opened !== null) {
    setOpened(null);
  }

  const isOpen = opened !== null && opened === thread;
  const offered = useOffered(options, isOpen);
  const hasColumns = hasColumnsIn(offered);

  return (
    <div className="flex items-center justify-end gap-1.5">
      <Later options={options} />
      <PickingPopover
        className={hasColumns ? "max-h-[calc(100vh-16px)] w-[min(632px,100vw-16px)]" : ""}
        firstFocus={SEARCH}
        isOpen={isOpen}
        label="Options"
        onGone={focusField}
        onOpen={(wanted) => setOpened(wanted ? thread : null)}
        trigger={<Control isEnabled={isOpen || isOffer(options)} options={options} />}
      >
        {opened !== null && <OptionsPicker options={offered} thread={opened} />}
      </PickingPopover>
    </div>
  );
}
