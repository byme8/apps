import { Button } from "@nobs/ui-kit-web/button";
import { isMac } from "@nobs/ui-kit-web/platform";
import { SettingsIcon } from "lucide-react";

import { intend } from "../link/store";
import { provide } from "../shell/keys";

const TIP = isMac ? "Settings (Cmd+,)" : "Settings (Ctrl+,)";

function openSettings(): void {
  intend({ kind: "openSettings" });
}

provide("settings", openSettings);

export function Gear() {
  return (
    <Button
      aria-label="Settings"
      data-tip={TIP}
      onClick={openSettings}
      size="icon-sm"
      variant="ghost-muted"
    >
      <SettingsIcon />
    </Button>
  );
}
