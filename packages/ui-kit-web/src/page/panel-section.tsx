import { Collapsible } from "@base-ui/react/collapsible";
import { ChevronDownIcon } from "lucide-react";
import type { ReactNode } from "react";

const TRIGGER = [
  "group/panel flex h-8 w-full cursor-pointer items-center gap-2 rounded-md px-2.5 text-left",
  "font-medium text-sm outline-none hover:bg-[var(--control-hover)] focus-visible:ring-2",
  "focus-visible:ring-inset focus-visible:ring-ring",
].join(" ");

const CHEVRON = [
  "size-3.5 shrink-0 text-muted-foreground transition-transform motion-reduce:transition-none",
  "-rotate-90 group-data-panel-open/panel:rotate-0",
].join(" ");

type PanelSectionProps = {
  children: ReactNode;
  count?: number | string;
  isOpenAtFirst?: boolean;
  title: string;
};

export function PanelSection(props: PanelSectionProps) {
  const { children, count, isOpenAtFirst = true, title } = props;

  return (
    <Collapsible.Root
      className="flex flex-col px-2 py-2 not-first:border-border not-first:border-t"
      data-slot="panel-section"
      defaultOpen={isOpenAtFirst}
      render={<section aria-label={title} />}
    >
      <h2>
        <Collapsible.Trigger className={TRIGGER}>
          <span className="min-w-0 flex-1 truncate">{title}</span>
          {count !== undefined && (
            <span className="font-normal text-muted-foreground text-small">{count}</span>
          )}
          <ChevronDownIcon aria-hidden className={CHEVRON} />
        </Collapsible.Trigger>
      </h2>
      <Collapsible.Panel className="px-2.5 pt-1 pb-2 text-sm">{children}</Collapsible.Panel>
    </Collapsible.Root>
  );
}
