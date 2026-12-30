import { Button } from "@nobs/ui-kit-web/button";
import { ChoiceMenu } from "@nobs/ui-kit-web/choice-menu";
import { type FilterItem, FilterList } from "@nobs/ui-kit-web/filter-list";
import { Kbd } from "@nobs/ui-kit-web/kbd";
import { AroundMenu, MenuItem, MenuSeparator } from "@nobs/ui-kit-web/menu";
import { PickingPopover } from "@nobs/ui-kit-web/popover";
import { Submenu } from "@nobs/ui-kit-web/submenu";
import { PlusIcon, SettingsIcon } from "lucide-react";
import { useState } from "react";

import { Line, Shown } from "../Shown";

const VARIANTS = ["default", "outline", "ghost", "ghost-muted", "destructive", "stop"] as const;

const LEVELS = [
  { value: "low", name: "Low", description: "Quick answers" },
  { value: "high", name: "High", description: null },
];

const AGENTS: FilterItem[] = ["Finder", "Report reader", "Writer"].map((name) => ({
  value: name,
  name,
  icon: null,
  sought: name,
  isChosen: name === "Writer",
}));

const ITEMS = (
  <>
    <MenuItem keys="F2">Rename</MenuItem>
    <Submenu label="Move to">
      <MenuItem>Research</MenuItem>
      <MenuItem>Archive</MenuItem>
    </Submenu>
    <MenuItem disabled>Restore</MenuItem>
    <MenuSeparator />
    <MenuItem isDestructive>Delete</MenuItem>
  </>
);

function Buttons() {
  return (
    <>
      <Line>
        {VARIANTS.map((variant) => (
          <Button key={variant} variant={variant}>
            {variant}
          </Button>
        ))}
      </Line>
      <Line>
        {VARIANTS.map((variant) => (
          <Button disabled key={variant} variant={variant}>
            {variant}
          </Button>
        ))}
      </Line>
      <Line>
        <Button aria-label="Add" data-tip="Add an agent" size="icon-sm" variant="outline">
          <PlusIcon />
        </Button>
        <Button aria-label="Settings" data-tip="Settings" size="icon-sm" variant="ghost">
          <SettingsIcon />
        </Button>
        <Button render={<a href="#/controls">A link that looks like a button</a>} />
      </Line>
    </>
  );
}

function Pickers() {
  const [level, setLevel] = useState("low");
  const [agent, setAgent] = useState("Writer");
  const [isOpen, setOpen] = useState(false);

  const pick = (value: string): void => {
    setAgent(value);
    setOpen(false);
  };

  return (
    <Line>
      <ChoiceMenu
        groups={[{ name: "Effort", levels: LEVELS }]}
        label="Effort"
        onPick={setLevel}
        value={level}
      >
        <Button>Effort: {level}</Button>
      </ChoiceMenu>
      <PickingPopover
        align="start"
        isOpen={isOpen}
        label="Agent"
        onGone={() => undefined}
        onOpen={setOpen}
        side="bottom"
        trigger={<Button>Agent: {agent}</Button>}
      >
        <FilterList hint="Search agents" items={AGENTS} onPick={pick} />
      </PickingPopover>
    </Line>
  );
}

export function Controls() {
  return (
    <>
      <Shown from="button" title="Buttons, disabled, and with a tooltip">
        <Buttons />
      </Shown>
      <Shown from="menu" title="Context menu">
        <AroundMenu items={ITEMS}>
          <div className="w-80 rounded-xl border border-dashed p-6 text-center text-sm">
            Right-click here
          </div>
        </AroundMenu>
      </Shown>
      <Shown from="choice-menu" title="Choice menu, and a popover with a filter list">
        <Pickers />
      </Shown>
      <Shown from="kbd" title="Keys">
        <Line>
          <Kbd>Cmd+K</Kbd>
        </Line>
      </Shown>
    </>
  );
}
