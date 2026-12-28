import { LoaderIcon } from "lucide-react";

export function Waiting({ text }: { text: string }) {
  return (
    <p
      className="flex flex-1 items-center justify-center gap-2 text-muted-foreground"
      role="status"
    >
      <LoaderIcon aria-hidden className="size-3.5 shrink-0 animate-spin" />
      {text}
    </p>
  );
}
