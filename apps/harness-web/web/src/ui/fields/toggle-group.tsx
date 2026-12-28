import { ToggleGroup as ToggleGroupPrimitive } from "@base-ui/react/toggle-group";

import { cn } from "../cn";

export function ToggleGroup<Value extends string>({
  className,
  ...rest
}: ToggleGroupPrimitive.Props<Value> & { className?: string }) {
  return (
    <ToggleGroupPrimitive<Value>
      className={cn(
        "flex w-fit shrink-0 gap-0.5 rounded-lg bg-input/40 p-0.5 *:focus-visible:z-10",
        className,
      )}
      data-slot="toggle-group"
      {...rest}
    />
  );
}
