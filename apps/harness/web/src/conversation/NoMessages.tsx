import { MessageSquareIcon } from "lucide-react";

const TILE = [
  "mb-4 flex size-9 items-center justify-center rounded-lg border border-border bg-popover",
  "shadow-xs/5 [@container_(height<150px)]:hidden",
].join(" ");

export function NoMessages() {
  return (
    <div className="absolute inset-0 [container-type:size]" data-testid="no-messages">
      <div className="flex h-full flex-col items-center justify-center px-5 text-center">
        <div className={TILE}>
          <MessageSquareIcon aria-hidden className="size-4.5" />
        </div>
        <p className="font-semibold text-[17px]/6 text-foreground">No messages yet</p>
        <p className="mt-1 text-muted-foreground [@container_(height<90px)]:hidden">
          Send a message to start the conversation.
        </p>
      </div>
    </div>
  );
}
