import { cn } from "@nobs/ui-kit-web/cn";
import { type ReactNode, useRef, useState } from "react";

import { intend, useSeen } from "../link/store";
import type { Large, View } from "../link/types";
import { Document } from "./large/Document";
import { useEscape } from "./large/escape";
import { Head } from "./large/Head";
import { Notices } from "./large/Notices";
import { useWayBack } from "./large/opening";
import { Refused } from "./large/Refused";
import { Site } from "./large/Site";
import { Waiting } from "./large/Waiting";
import { Zoomed } from "./large/Zoomed";
import { type PageZoom, usePageZoom } from "./large/zooming";

type Blocked = { address: string; hosts: string[] };

type BodyProps = {
  large: Large;
  zoom: PageZoom;
  onHosts: (address: string, hosts: string[]) => void;
  onClose: () => void;
};

function Body({ large, zoom, onHosts, onClose }: BodyProps) {
  const { number, title, view } = large;

  switch (view.kind) {
    case "waiting":
      return <Waiting text={view.text} />;
    case "document":
      return (
        <Zoomed zoom={zoom}>
          <Document
            address={view.address}
            onHosts={onHosts}
            onLeave={onClose}
            title={title}
            zoom={zoom}
          />
        </Zoomed>
      );
    case "site":
      return (
        <Zoomed refits zoom={zoom}>
          <Site address={view.address} key={view.address} title={title} />
        </Zoomed>
      );
    case "refused":
      return <Refused number={number} text={view.text} url={view.url} />;
  }
}

function hostsOf(blocked: Blocked | null, view: View): string[] {
  const isShown = view.kind === "document" && blocked?.address === view.address;

  return isShown ? blocked.hosts : [];
}

function View({ large }: { large: Large }) {
  const { number, title, view } = large;
  const [blocked, setBlocked] = useState<Blocked | null>(null);
  const root = useRef<HTMLElement>(null);
  const zoom = usePageZoom();
  const close = (): void => intend({ kind: "closeLarge", number });

  useWayBack(root);
  useEscape(root, close);

  return (
    <section
      aria-label={title}
      className="absolute inset-0 z-10 flex flex-col bg-background"
      ref={root}
    >
      <Head large={large} onClose={close} zoom={zoom} />
      <Notices hosts={hostsOf(blocked, view)} note={view.kind === "document" ? view.note : null} />
      <div className="relative flex min-h-0 flex-1 flex-col">
        <Body
          large={large}
          onClose={close}
          onHosts={(address, hosts) => setBlocked({ address, hosts })}
          zoom={zoom}
        />
      </div>
    </section>
  );
}

export function LargeView({ children }: { children: ReactNode }) {
  const large = useSeen((seen) => seen.large);

  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      <div
        className={cn("flex min-h-0 flex-1 flex-col", large && "invisible")}
        inert={large !== null}
      >
        {children}
      </div>
      {large && <View key={large.number} large={large} />}
    </div>
  );
}
