import { intendFurther } from "../../link/further";
import type { DevicesAct } from "../../link/types";

export function actOnDevices(act: DevicesAct): void {
  intendFurther({ kind: "settings", act: { kind: "devices", act } });
}
