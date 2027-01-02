import { Button } from "@nobs/ui-kit-web/button";

import type { PairingCode } from "../../link/types";
import { SettingsRow, SMALL } from "../layout";
import { actOnDevices } from "./act";

const ABOUT = "A paired device can run any command on this Mac.";

function Code({ code }: { code: PairingCode }) {
  return (
    <div className="flex flex-wrap items-center gap-5 px-4 py-4" data-slot="pairing-code">
      <svg
        aria-label="Pairing code"
        className="size-56 shrink-0 rounded-lg bg-white"
        role="img"
        shapeRendering="crispEdges"
        viewBox={`0 0 ${code.size} ${code.size}`}
      >
        <path d={code.path} fill="black" />
      </svg>
      <div className="min-w-48 flex-1 space-y-3">
        <p className="text-sm">Scan this code with the other device, or open the link there.</p>
        <p className={SMALL}>It works once, for 10 minutes. Show it to nobody else.</p>
        <div className="flex flex-wrap gap-2">
          <Button className="h-7 text-sm" onClick={() => actOnDevices({ kind: "copyLink" })}>
            Copy link
          </Button>
          <Button
            className="h-7 text-sm"
            onClick={() => actOnDevices({ kind: "stopPairing" })}
            variant="ghost-muted"
          >
            Stop pairing
          </Button>
        </div>
      </div>
    </div>
  );
}

type PairProps = { code: PairingCode | null; canPair: boolean };

export function PairRow({ code, canPair }: PairProps) {
  const pair = (): void => {
    if (canPair) {
      actOnDevices({ kind: "pair" });
    }
  };

  return (
    <>
      <SettingsRow about={<p className={SMALL}>{ABOUT}</p>} title="Pair a device">
        <Button aria-disabled={!canPair} className="h-7 min-w-16 text-sm" onClick={pair}>
          {code ? "New code" : "Pair"}
        </Button>
      </SettingsRow>
      {code && <Code code={code} />}
    </>
  );
}
