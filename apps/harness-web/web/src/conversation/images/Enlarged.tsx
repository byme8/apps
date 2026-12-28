import { Dialog } from "@base-ui/react/dialog";
import { XIcon } from "lucide-react";
import { useEffect } from "react";
import { create } from "zustand";

import { focusMessage } from "../../shell/places";

const BACKDROP = [
  "fixed inset-0 z-50 bg-black/70 transition-opacity duration-150",
  "data-starting-style:opacity-0 motion-reduce:transition-none",
].join(" ");

const CLOSE = [
  "fixed top-4 right-4 flex size-8 cursor-pointer items-center justify-center rounded-full",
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

function Popup({ address, name, from }: Enlarged) {
  return (
    <Dialog.Portal>
      <Dialog.Backdrop className={BACKDROP} />
      <Dialog.Viewport className="fixed inset-0 z-50 flex items-center justify-center p-10">
        <Dialog.Popup
          aria-label={name}
          className="flex max-h-full max-w-full outline-none"
          data-slot="picture-popup"
          finalFocus={() => giveFocusBack(from)}
        >
          <img
            alt={name}
            className="max-h-[calc(100vh-5rem)] max-w-full rounded-lg object-contain"
            draggable={false}
            src={address}
          />
          <Dialog.Close aria-label="Close" className={CLOSE}>
            <XIcon aria-hidden className="size-4" />
          </Dialog.Close>
        </Dialog.Popup>
      </Dialog.Viewport>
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
