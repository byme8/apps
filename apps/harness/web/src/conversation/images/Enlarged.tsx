import { Dialog } from "@base-ui/react/dialog";
import { XIcon } from "lucide-react";
import { useEffect } from "react";
import { create } from "zustand";

import { focusMessage } from "../../shell/places";
import { ZoomedPicture } from "./ZoomedPicture";

const BACKDROP = [
  "fixed inset-0 z-50 bg-black/70 transition-opacity duration-150",
  "data-starting-style:opacity-0 motion-reduce:transition-none",
].join(" ");

const CLOSE = [
  "fixed top-4 right-4 z-10 flex size-8 cursor-pointer items-center justify-center rounded-full",
  "bg-black/60 text-white outline-none focus-visible:ring-2 focus-visible:ring-white",
].join(" ");

type Enlarged = { address: string; name: string; from: HTMLElement };

const useEnlarged = create<{ now: Enlarged | null }>()(() => ({ now: null }));

function close(): void {
  useEnlarged.setState({ now: null });
}

function giveFocusBack(from: HTMLElement | undefined): HTMLElement | boolean {
  if (from?.isConnected) {
    return from;
  }

  setTimeout(focusMessage);

  return false;
}

export function enlarge(now: Enlarged): void {
  useEnlarged.setState({ now });
}

function Popup({ name, from, ...rest }: Enlarged) {
  return (
    <Dialog.Portal>
      <Dialog.Backdrop className={BACKDROP} />
      <Dialog.Popup
        aria-label={name}
        className="fixed inset-0 z-50 outline-none"
        data-slot="picture-popup"
        finalFocus={() => giveFocusBack(from)}
      >
        <Dialog.Close aria-label="Close" className={CLOSE}>
          <XIcon aria-hidden className="size-4" />
        </Dialog.Close>
        <ZoomedPicture name={name} onClose={close} {...rest} />
      </Dialog.Popup>
    </Dialog.Portal>
  );
}

export function EnlargedPicture() {
  const now = useEnlarged((enlarged) => enlarged.now);

  useEffect(() => close, []);

  return (
    <Dialog.Root onOpenChange={close} open={now !== null}>
      {now && <Popup {...now} />}
    </Dialog.Root>
  );
}
