import { ExternalLinkIcon } from "lucide-react";

import { intend } from "../../link/store";
import { Button } from "../../ui/button";

type OpenOutsideProps = { number: number; variant: "ghost" | "outline" };

export function OpenOutside({ number, variant }: OpenOutsideProps) {
  return (
    <Button onClick={() => intend({ kind: "openSiteOutside", number })} variant={variant}>
      <ExternalLinkIcon aria-hidden className="size-3.5" />
      Open in browser
    </Button>
  );
}
