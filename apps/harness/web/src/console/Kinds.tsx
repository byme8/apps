import { cn } from "@nobs/ui-kit-web/cn";
import {
  BrainIcon,
  ChartColumnIcon,
  CircleHelpIcon,
  FileCodeIcon,
  FilePlusIcon,
  FileTextIcon,
  GlobeIcon,
  ListTodoIcon,
  type LucideIcon,
  PaintbrushIcon,
  PencilIcon,
  SearchIcon,
  ShieldBanIcon,
  SquareTerminalIcon,
  WrenchIcon,
} from "lucide-react";

import type { Kind, KindForm } from "../link/types";
import { SettingsSection } from "../settings/layout";
import { toggleForm } from "./acts";
import { Form } from "./forms/Form";
import { useHere } from "./keep";
import { Press, type Why } from "./Reason";

const KINDS: Record<Kind, [icon: LucideIcon, about: string]> = {
  think: [BrainIcon, "Show a thought of the agent"],
  read: [FileTextIcon, "Read a file"],
  edit: [PencilIcon, "Change a file"],
  create: [FilePlusIcon, "Create a file"],
  command: [SquareTerminalIcon, "Run a command"],
  search: [SearchIcon, "Search in the files"],
  fetch: [GlobeIcon, "Fetch a page"],
  other: [WrenchIcon, "Use a tool of any name"],
  question: [CircleHelpIcon, "Ask the person in Harness"],
  plan: [ListTodoIcon, "Show a plan and how far it is"],
  page: [ChartColumnIcon, "Show a page in the reply"],
  blockedPage: [ShieldBanIcon, "Show a page that asks for a host that is not allowed"],
  pageFile: [FileCodeIcon, "Show a page from a file"],
  changeSource: [PaintbrushIcon, "Change the file of a page that is shown"],
};

function KindButton({ form, isOpen, why }: { form: KindForm; isOpen: boolean; why: Why }) {
  const [Icon, about] = KINDS[form.kind];

  return (
    <Press
      about={isOpen ? undefined : about}
      aria-expanded={isOpen}
      className={cn("text-muted-foreground", isOpen && "bg-accent text-foreground")}
      data-kind={form.kind}
      onPress={() => toggleForm(form)}
      variant="ghost"
      why={why}
    >
      <Icon aria-hidden />
      {form.label}
    </Press>
  );
}

export function Kinds({ kinds, why }: { kinds: KindForm[]; why: Why }) {
  const form = useHere((kept) => kept.form);
  const open = kinds.find(({ kind }) => kind === form?.filled.kind);

  return (
    <SettingsSection title="Act as the agent">
      <div className="flex flex-wrap gap-1 p-2">
        {kinds.map((one) => (
          <KindButton form={one} isOpen={one === open} key={one.kind} why={why} />
        ))}
      </div>
      {form && open && <Form form={form} key={form.number} kind={open} why={why} />}
    </SettingsSection>
  );
}
