import { MESSAGE_BOX } from "../../../web/test/fixtures/message-box";
import { pictured } from "../../checks/support/pictured";
import type { Scene } from "../../snapshots";

export const scenes: Scene[] = Object.entries(MESSAGE_BOX).map(([name, changes]) => ({
  name: `stub-message-box-${name}`,
  appearance: "light",
  subject: "window",
  batch: pictured(...changes),
}));
