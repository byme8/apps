import { Button } from "@nobs/ui-kit-web/button";
import { ExternalLinkIcon } from "lucide-react";

import { intend } from "../../link/store";

type OpenOutsideProps = { number: number; variant: "ghost" | "outline" };

export function OpenOutside({ number, variant }: OpenOutsideProps) {
  return (
    <Button onClick={() => intend({ kind: "openSiteOutside", number })} variant={variant}>
      <ExternalLinkIcon aria-hidden className="size-3.5" />
      Open in browser
    </Button>
  );
}
