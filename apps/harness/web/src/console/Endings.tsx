import { Menu } from "@base-ui/react/menu";
import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import { MenuItem, MenuSeparator } from "@nobs/ui-kit-web/menu";
import { ChevronDownIcon } from "lucide-react";
import { Fragment, useState } from "react";

import type { Ending, Whys } from "../link/types";
import { end } from "./acts";
import { COMPACT, Reason, type Why } from "./Reason";

const TITLE = "Other ways to end";

const POPUP = [
  "max-h-(--available-height) min-w-40 overflow-y-auto rounded-lg border border-border",
  "bg-popover p-1 shadow-[0_16px_40px_-18px_rgb(0_0_0/55%)] outline-none",
  "dark:shadow-[0_18px_44px_-18px_rgb(0_0_0/80%)]",
].join(" ");

type Way = { how: Ending; name: string; about: string; needs: "end" | "act"; isFirst?: boolean };

const WAYS: Way[] = [
  {
    how: "tokenLimit",
    name: "Token limit",
    about: "The reply was cut off because it became too long",
    needs: "end",
  },
  {
    how: "tooManyTurns",
    name: "Too many turns",
    about: "The agent used up the steps it may take for one message",
    needs: "end",
  },
  { how: "refusal", name: "Refusal", about: "The model refuses to go on", needs: "end" },
  {
    how: "signIn",
    name: "Sign-in error",
    about: "The agent is signed out; the message returns to the message box",
    needs: "end",
    isFirst: true,
  },
  {
    how: "agentError",
    name: "Agent error",
    about: "The model cannot be reached; the session goes on after Retry",
    needs: "end",
  },
  {
    how: "crash",
    name: "Crash",
    about: "The agent's process ends, and the session with it",
    needs: "act",
    isFirst: true,
  },
  {
    how: "serverExit",
    name: "Server exit",
    about: "The server that Harness talks to ends",
    needs: "act",
  },
];

function WayItem({ way: { how, name, about }, why }: { way: Way; why: Why }) {
  return (
    <Reason about={about} side="left" why={why}>
      <MenuItem
        aria-description={why ?? about}
        aria-disabled={why !== null}
        className="aria-disabled:cursor-not-allowed aria-disabled:opacity-64"
        closeOnClick={why === null}
        onClick={why === null ? () => end(how) : undefined}
      >
        {name}
      </MenuItem>
    </Reason>
  );
}

export function Endings({ why }: { why: Whys }) {
  const [isOpen, setIsOpen] = useState(false);
  const isOff = why.act !== null;

  return (
    <Menu.Root onOpenChange={(wanted) => setIsOpen(wanted && !isOff)} open={isOpen && !isOff}>
      <Reason about={TITLE} isQuiet={isOpen && !isOff} why={why.act}>
        <Menu.Trigger
          render={
            <Button
              aria-description={why.act ?? undefined}
              aria-disabled={isOff}
              aria-label={TITLE}
              className={cn(COMPACT, "w-7")}
              size="icon-sm"
              variant="ghost"
            />
          }
        >
          <ChevronDownIcon aria-hidden />
        </Menu.Trigger>
      </Reason>
      <Menu.Portal>
        <Menu.Positioner align="end" className="z-[130]" side="top" sideOffset={4}>
          <Menu.Popup aria-label={TITLE} className={POPUP} data-slot="menu-popup">
            {WAYS.map((way) => (
              <Fragment key={way.how}>
                {way.isFirst && <MenuSeparator />}
                <WayItem way={way} why={why[way.needs]} />
              </Fragment>
            ))}
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  );
}
