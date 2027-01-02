import { Button } from "@nobs/ui-kit-web/button";
import { Checkbox } from "@nobs/ui-kit-web/checkbox";

import type { Devices } from "../../link/types";
import { SettingsRow, SettingsSection, SMALL } from "../layout";
import { actOnDevices } from "./act";
import { DeviceRow } from "./DeviceRow";
import { PairRow } from "./PairRow";

const TITLE = "Share this Mac";

function About({ devices }: { devices: Devices }) {
  return (
    <div className="space-y-1.5 text-pretty">
      <p className={SMALL}>
        Your paired devices see the threads of this Mac and answer them, in the local network.
      </p>
      {devices.waits !== null && <p className={SMALL}>{devices.waits}</p>}
      {devices.trouble !== null && (
        <p className="readable break-words text-body" role="status">
          {devices.trouble}
        </p>
      )}
      {devices.hasPortTaken && (
        <Button className="h-7 text-sm" onClick={() => actOnDevices({ kind: "otherPort" })}>
          Use another port
        </Button>
      )}
    </div>
  );
}

export function DevicesSection({ devices }: { devices: Devices }) {
  return (
    <SettingsSection title="Devices">
      <SettingsRow about={<About devices={devices} />} title={TITLE}>
        <Checkbox
          aria-label={TITLE}
          checked={devices.isOn}
          disabled={!devices.canShare}
          onCheckedChange={(isOn) => actOnDevices({ kind: "share", isOn })}
        />
      </SettingsRow>
      {devices.isOn && <PairRow canPair={devices.canPair} code={devices.code} />}
      {devices.devices.map((device) => (
        <DeviceRow device={device} key={device.key} />
      ))}
    </SettingsSection>
  );
}
