import { Button } from "@nobs/ui-kit-web/button";
import { Checkbox } from "@nobs/ui-kit-web/checkbox";

import { useNow } from "../../limits/clock";
import { momentOf } from "../../limits/time";
import type { PairedDevice } from "../../link/types";
import { SettingsRow } from "../layout";
import { actOnDevices } from "./act";

export function DeviceRow({ device }: { device: PairedDevice }) {
  const { key, name, seesOurs, isConnected, lastSeen } = device;
  const now = useNow();
  const state = isConnected ? "Connected" : `Last seen ${momentOf(lastSeen, now)}`;

  const see = (isOn: boolean): void => actOnDevices({ kind: "seesOurs", key, isOn });

  return (
    <SettingsRow
      about={
        <label className="flex min-h-6 w-fit cursor-pointer items-center gap-2 text-sm">
          <Checkbox checked={seesOurs} onCheckedChange={see} />
          Can see this Mac's threads
        </label>
      }
      of={state}
      title={name}
    >
      <Button
        aria-label={`Unpair ${name}`}
        className="h-7 text-sm"
        onClick={() => actOnDevices({ kind: "unpair", key })}
      >
        Unpair
      </Button>
    </SettingsRow>
  );
}
