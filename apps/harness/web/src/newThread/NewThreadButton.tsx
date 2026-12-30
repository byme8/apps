import { Dialog } from "@base-ui/react/dialog";
import { Button } from "@nobs/ui-kit-web/button";
import { SquarePenIcon } from "lucide-react";
import { useState } from "react";

import { useSeen } from "../link/store";
import { addFolder, startThread } from "../shell/keys";
import { goBack } from "../shell/places";
import { NEW_THREAD_TIP } from "../shell/words";
import { FolderList } from "./FolderList";
import { offeredFor, startFrom } from "./folders";

const POPUP = [
  "fixed top-[16vh] left-1/2 z-[125] flex max-h-[min(23rem,80vh)] w-[min(440px,100vw-32px)]",
  "-translate-x-1/2 flex-col overflow-hidden rounded-lg border border-border bg-popover",
  "text-popover-foreground shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] outline-none",
  "dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
].join(" ");

function startIn(folder: string | null): void {
  if (folder === null) {
    addFolder();
  } else {
    startThread(folder);
  }
}

function AskFolder({ onClose }: { onClose: () => void }) {
  const folders = useSeen((seen) => seen.folders);
  const head = useSeen((seen) => seen.head);

  const close = (): void => {
    onClose();
    setTimeout(goBack);
  };

  const pick = (folder: string | null): void => {
    onClose();
    setTimeout(() => startIn(folder));
  };

  return (
    <Dialog.Root onOpenChange={(isOpen) => !isOpen && close()} open>
      <Dialog.Portal>
        <Dialog.Backdrop className="fixed inset-0 z-[120] bg-black/32" />
        <Dialog.Popup
          aria-label="New thread"
          className={POPUP}
          data-slot="popover-popup"
          finalFocus={false}
        >
          <FolderList
            hint="New thread in…"
            offered={offeredFor(folders, head, false)}
            onPick={pick}
          />
        </Dialog.Popup>
      </Dialog.Portal>
    </Dialog.Root>
  );
}

export function NewThreadButton({ isListed }: { isListed: boolean }) {
  const [isAsking, setAsking] = useState(false);

  const start = (): void => {
    const { folders, head } = useSeen.getState();
    const how = startFrom(folders, head);

    if (how.kind === "ask") {
      setAsking(true);
    } else {
      startIn(how.kind === "add" ? null : how.folder);
    }
  };

  return (
    <>
      <Button
        aria-label="New thread"
        data-passing=""
        data-tip={NEW_THREAD_TIP}
        disabled={!isListed}
        onClick={start}
        size="icon-sm"
        variant="ghost-muted"
      >
        <SquarePenIcon />
      </Button>
      {isAsking && <AskFolder onClose={() => setAsking(false)} />}
    </>
  );
}
