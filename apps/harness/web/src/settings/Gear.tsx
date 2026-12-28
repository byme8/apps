import { SettingsIcon } from "lucide-react";

import { intend } from "../link/store";
import { provide } from "../shell/keys";
import { isMac } from "../shell/words";
import { Button } from "../ui/button";

const TIP = isMac ? "Settings (Cmd+,)" : "Settings (Ctrl+,)";

function openSettings(): void {
  intend({ kind: "openSettings" });
}

provide("settings", openSettings);

export function Gear() {
  return (
    <Button
      aria-label="Settings"
      className="in-data-sidebar:m-2 in-data-sidebar:self-start"
      data-tip={TIP}
      onClick={openSettings}
      size="icon-sm"
      variant="ghost-muted"
    >
      <SettingsIcon />
    </Button>
  );
}
