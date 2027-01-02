import { cn } from "@nobs/ui-kit-web/cn";
import { type ReactNode, useRef } from "react";

import { intend, useSeen } from "../link/store";
import type { Large } from "../link/types";
import { type OnHosts, useBlocked } from "./large/blocked";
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

type BodyProps = {
  large: Large;
  zoom: PageZoom;
  onHosts: OnHosts;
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

function View({ large }: { large: Large }) {
  const { number, title, view } = large;
  const [hosts, setHosts] = useBlocked(view.kind === "document" ? view.address : null);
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
      <Notices hosts={hosts} note={view.kind === "document" ? view.note : null} />
      <div className="relative flex min-h-0 flex-1 flex-col">
        <Body large={large} onClose={close} onHosts={setHosts} zoom={zoom} />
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
