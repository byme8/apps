import { CircleAlertIcon, CircleCheckIcon, InfoIcon, TriangleAlertIcon } from "lucide-react";
import type { ComponentProps, ReactNode } from "react";

import { cn } from "../cn";

type NoticeKind = "info" | "success" | "warning" | "error";

const LOOKS = {
  info: {
    Icon: InfoIcon,
    box: "border-accent-brand/32 bg-accent-brand/4",
    ink: "text-accent-brand",
  },
  success: { Icon: CircleCheckIcon, box: "border-success/32 bg-success/4", ink: "text-success" },
  warning: { Icon: TriangleAlertIcon, box: "border-warning/32 bg-warning/4", ink: "text-warning" },
  error: {
    Icon: CircleAlertIcon,
    box: "border-destructive/32 bg-destructive/4",
    ink: "text-destructive-foreground",
  },
};

const BOX = [
  "flex items-start gap-2 rounded-lg border px-3 py-2.5 text-sm outline-none",
  "focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring",
].join(" ");

type NoticeProps = Omit<ComponentProps<"div">, "title"> & {
  action?: ReactNode;
  kind?: NoticeKind;
  title?: ReactNode;
};

export function Notice({
  action,
  children,
  className,
  kind = "info",
  title,
  ...props
}: NoticeProps) {
  const { Icon, box, ink } = LOOKS[kind];

  return (
    <div
      className={cn(BOX, box, className)}
      data-slot="notice"
      role={kind === "error" ? "alert" : "status"}
      {...props}
    >
      <Icon aria-hidden className={cn("mt-0.5 size-4 shrink-0", ink)} />
      <div className="wrap-anywhere min-w-0 flex-1 space-y-1">
        {title && <p className="font-medium">{title}</p>}
        {children && <div>{children}</div>}
      </div>
      {action && <div className="-my-1 flex min-h-7 shrink-0 items-center gap-2">{action}</div>}
    </div>
  );
}
