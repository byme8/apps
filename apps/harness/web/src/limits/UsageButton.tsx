import { Button } from "@nobs/ui-kit-web/button";
import { ChartNoAxesColumnIcon } from "lucide-react";

import { provide } from "../shell/keys";
import { USAGE_TIP } from "../shell/words";
import { openUsage, toggleUsage } from "./open";

provide("usage", toggleUsage);

export function UsageButton() {
  return (
    <Button
      aria-label="Usage"
      data-tip={USAGE_TIP}
      onClick={openUsage}
      size="icon-sm"
      variant="ghost-muted"
    >
      <ChartNoAxesColumnIcon />
    </Button>
  );
}
