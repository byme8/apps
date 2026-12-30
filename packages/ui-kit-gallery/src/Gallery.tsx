import { PageBody, PageFrame } from "@nobs/ui-kit-web/page-frame";
import { PageHead } from "@nobs/ui-kit-web/page-head";
import { Select, SelectItem, SelectPopup, SelectTrigger } from "@nobs/ui-kit-web/select";
import { type Appearance, useDocumentIn, useShadeOf } from "@nobs/ui-kit-web/shade";
import { NavGroup, NavItem, SideBody, SideFoot, SideHead } from "@nobs/ui-kit-web/side-nav";
import { Toggle } from "@nobs/ui-kit-web/toggle";
import { ToggleGroup } from "@nobs/ui-kit-web/toggle-group";
import { Tooltips } from "@nobs/ui-kit-web/tooltip";
import { useState } from "react";

import { Code } from "./pages/Code";
import { Controls } from "./pages/Controls";
import { Dialogs } from "./pages/Dialogs";
import { Fields } from "./pages/Fields";
import { Lists } from "./pages/Lists";
import { Messages } from "./pages/Messages";
import { Pages } from "./pages/Pages";
import { Tables } from "./pages/Tables";
import { usePlace } from "./place";
import { ShadeContext } from "./shade";

const APPEARANCES: Appearance[] = ["system", "light", "dark"];
const ORGANIZATIONS = ["Northwind", "Contoso"];

const PAGE_PARTS = [
  { id: "pages", title: "Page head and tabs", Shows: Pages },
  { id: "tables", title: "Tables", Shows: Tables },
  { id: "lists", title: "Lists and Markdown", Shows: Lists },
  { id: "code", title: "Log rows and diffs", Shows: Code },
  { id: "messages", title: "Messages and states", Shows: Messages },
];

const CONTROLS = [
  { id: "controls", title: "Buttons and menus", Shows: Controls },
  { id: "fields", title: "Fields", Shows: Fields },
  { id: "dialogs", title: "Dialogs", Shows: Dialogs },
];

const ALL = [...PAGE_PARTS, ...CONTROLS];

function Organization() {
  const [chosen, setChosen] = useState<string | null>("Northwind");

  return (
    <Select onValueChange={setChosen} value={chosen}>
      <SelectTrigger aria-label="Organization" className="w-full">
        {chosen}
      </SelectTrigger>
      <SelectPopup label="Organization">
        {ORGANIZATIONS.map((name) => (
          <SelectItem key={name} value={name}>
            {name}
          </SelectItem>
        ))}
      </SelectPopup>
    </Select>
  );
}

function Group({ at, of, title }: { at: string; of: typeof ALL; title: string }) {
  return (
    <NavGroup title={title}>
      {of.map((page) => (
        <NavItem
          aria-current={page.id === at ? "page" : undefined}
          href={`#/${page.id}`}
          key={page.id}
        >
          {page.title}
        </NavItem>
      ))}
    </NavGroup>
  );
}

type AppearanceProps = { chosen: Appearance; onChoose: (next: Appearance) => void };

function AppearanceChoice({ chosen, onChoose }: AppearanceProps) {
  return (
    <ToggleGroup
      aria-label="Appearance"
      onValueChange={([next]) => next && onChoose(next)}
      value={[chosen]}
    >
      {APPEARANCES.map((appearance) => (
        <Toggle key={appearance} value={appearance}>
          {appearance}
        </Toggle>
      ))}
    </ToggleGroup>
  );
}

export function Gallery() {
  const at = usePlace("pages");
  const [appearance, setAppearance] = useState<Appearance>("system");
  const shade = useShadeOf(appearance);
  const page = ALL.find(({ id }) => id === at) ?? ALL[0];

  useDocumentIn(shade);

  const side = (
    <>
      <SideHead>
        <span className="px-2.5 font-semibold text-sm">UI kit</span>
        <Organization />
      </SideHead>
      <SideBody>
        <Group at={at} of={PAGE_PARTS} title="Page" />
        <Group at={at} of={CONTROLS} title="Controls" />
      </SideBody>
      <SideFoot>
        <AppearanceChoice chosen={appearance} onChoose={setAppearance} />
      </SideFoot>
    </>
  );

  return (
    <ShadeContext value={shade}>
      <PageFrame side={side}>
        {page && (
          <PageBody className="gap-10">
            {page.id !== "pages" && <PageHead title={page.title} />}
            <page.Shows />
          </PageBody>
        )}
      </PageFrame>
      <Tooltips />
    </ShadeContext>
  );
}
