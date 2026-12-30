import { CheckIcon, ClockIcon } from "lucide-react";

import type { Receipt as State } from "../../link/types";

const LINE = "flex items-center gap-1 px-1 text-muted-foreground text-small [&>svg]:size-3.5";

export function Receipt({ receipt }: { receipt: State }) {
  const isDelivered = receipt === "delivered";
  const Icon = isDelivered ? CheckIcon : ClockIcon;

  return (
    <p className={LINE} data-receipt={receipt}>
      <Icon aria-hidden />
      {isDelivered ? "Delivered" : "Not delivered yet"}
    </p>
  );
}
