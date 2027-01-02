import { type RefObject, useLayoutEffect, useRef, useState } from "react";

import { Frame } from "../Frame";
import type { Shown } from "../hear";
import type { PageZoom } from "./zooming";
import { type Kept, type Memory, newMemory } from "./memory";
import { useRevisions } from "./revisions";

type DocumentProps = {
  address: string;
  title: string;
  zoom?: PageZoom;
  kept?: Kept;
  onHosts: (address: string, hosts: string[]) => void;
  onLeave: () => void;
  onTaken?: () => void;
};

type VersionProps = Omit<DocumentProps, "kept"> & {
  isNext: boolean;
  memory: Memory;
  onReady: (address: string) => void;
};

function useFocusKept(
  frame: RefObject<HTMLIFrameElement | null>,
  memory: Memory,
  isShown: boolean,
): void {
  useLayoutEffect(() => {
    if (!isShown) {
      return undefined;
    }

    const { current } = frame;

    memory.shown(current);

    return () => memory.left(current);
  }, [frame, isShown, memory]);
}

function Version({ address, isNext, memory, onReady, ...rest }: VersionProps) {
  const { title, zoom, onHosts, onLeave, onTaken } = rest;
  const frame = useRef<HTMLIFrameElement>(null);

  useFocusKept(frame, memory, !isNext);

  const hear = (said: Shown): void => {
    if (said.kind === "blocked") {
      onHosts(address, said.hosts);
    } else if (said.kind === "placed" && isNext) {
      onReady(address);
    } else if (said.kind === "scrolled" && !isNext) {
      memory.keep({ x: said.x, y: said.y });
    } else if (said.kind === "pinched" && !isNext) {
      zoom?.pinchInPage(said.factor, said);
    } else if (said.kind === "sideways" && !isNext) {
      zoom?.slide(said.distance);
    } else if (said.kind === "zoomed" && !isNext) {
      zoom?.step(said.step);
    }
  };

  return (
    <Frame
      address={address}
      frame={frame}
      isNext={isNext}
      onLeave={onLeave}
      onLoad={() => {
        if (!memory.restore(frame.current) && isNext) {
          onReady(address);
        }
      }}
      onSaid={hear}
      onTaken={onTaken}
      title={title}
    />
  );
}

export function Document({ address, kept, ...rest }: DocumentProps) {
  const [{ shown, next }, reveal] = useRevisions(address);
  const [memory] = useState(() => newMemory(kept));

  return [next, shown].map((one) => {
    return one === null ? null : (
      <Version
        address={one}
        isNext={one === next}
        key={one}
        memory={memory}
        onReady={reveal}
        {...rest}
      />
    );
  });
}
