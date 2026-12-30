import { mergeProps } from "@base-ui/react/merge-props";
import { useRender } from "@base-ui/react/use-render";

import { cn } from "../cn";

const LINK = [
  "wrap-anywhere cursor-pointer rounded-sm outline-none underline-offset-2 hover:underline",
  "focus-visible:ring-2 focus-visible:ring-ring",
].join(" ");

type TextLinkProps = useRender.ComponentProps<"a"> & { isPlain?: boolean };

export function TextLink({ className, isPlain = false, render, ...props }: TextLinkProps) {
  const own = {
    className: cn(LINK, isPlain ? "font-medium text-foreground" : "text-accent-brand", className),
    "data-slot": "text-link",
  };

  return useRender({ defaultTagName: "a", props: mergeProps<"a">(own, props), render });
}
