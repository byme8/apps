import { PickingPopover } from "@nobs/ui-kit-web/popover";
import { type ReactNode, useState } from "react";

import { intend, useSeen } from "../link/store";
import type { Head } from "../link/types";
import { focusField } from "../requests/focus";
import { FolderList } from "./FolderList";
import { offeredFor } from "./folders";
import { useIsHero } from "./hero";

const HEADLINE = [
  "flex max-w-full flex-wrap items-center justify-center text-[22px]/[30px]",
  "min-[720px]:text-[30px]/[38px]",
].join(" ");

const FOLDER = [
  "flex min-w-0 max-w-full cursor-pointer rounded-md px-1 font-medium outline-none",
  "hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset",
  "data-popup-open:bg-accent",
].join(" ");

const FADE = [
  "pointer-events-none absolute inset-x-0 bottom-0 h-6 bg-linear-to-t from-background",
  "to-transparent",
].join(" ");

function DraftFolder({ head }: { head: Head }) {
  const { thread, folder, path } = head;
  const folders = useSeen((seen) => seen.folders);
  const [isOpen, setOpen] = useState(false);

  const pick = (picked: string | null): void => {
    setOpen(false);

    if (picked !== path) {
      intend({ kind: "compose", thread, act: { kind: "moveDraft", folder: picked } });
    }
  };

  const trigger = (
    <button aria-label={`Folder: ${folder}`} className={FOLDER} data-tip={path} type="button">
      <span className="min-w-0 truncate border-input border-b">{folder}</span>
    </button>
  );

  return (
    <PickingPopover
      align="center"
      className="max-h-[min(23rem,100vh-16px)] w-72"
      isOpen={isOpen}
      label="Folders"
      onGone={focusField}
      onOpen={setOpen}
      side="bottom"
      trigger={trigger}
    >
      <FolderList hint="Search folders" offered={offeredFor(folders, head, true)} onPick={pick} />
    </PickingPopover>
  );
}

function Hero({ head }: { head: Head }) {
  return (
    <div className="absolute inset-0 flex flex-col items-center justify-end gap-1.5 px-5 pb-5">
      <h2 className={HEADLINE}>
        <span className="pe-1">What should we build in</span>
        <DraftFolder head={head} key={head.thread} />
        <span className="-ms-1">?</span>
      </h2>
      {head.place && (
        <p className="max-w-full truncate text-muted-foreground" data-place="">
          {head.place}
        </p>
      )}
    </div>
  );
}

export function DraftHead({ head, children }: { head: Head | null; children: ReactNode }) {
  const isHero = useIsHero();

  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      {children}
      {head && isHero ? <Hero head={head} /> : <div aria-hidden className={FADE} />}
    </div>
  );
}
