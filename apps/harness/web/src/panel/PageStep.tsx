import type { OnHosts } from "../page/large/blocked";
import { Document } from "../page/large/Document";
import type { Kept } from "../page/large/memory";
import { close, closeIfOver } from "./open";

const places = new Map<number, Kept>();

function keptOf(step: number): Kept {
  const kept = places.get(step) ?? { place: null };

  places.set(step, kept);

  return kept;
}

type PageStepProps = { step: number; address: string; name: string; onHosts: OnHosts };

export function PageStep({ step, address, name, onHosts }: PageStepProps) {
  return (
    <Document
      address={address}
      kept={keptOf(step)}
      onHosts={onHosts}
      onLeave={close}
      onTaken={closeIfOver}
      title={name}
    />
  );
}
