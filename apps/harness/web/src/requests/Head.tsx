import { Button } from "@nobs/ui-kit-web/button";
import { cn } from "@nobs/ui-kit-web/cn";
import {
  ChevronDownIcon,
  ChevronLeftIcon,
  ChevronRightIcon,
  ShieldIcon,
  XIcon,
} from "lucide-react";
import type { ReactNode } from "react";

import type { Request } from "../link/types";
import { keepFocus } from "./focus";
import { asksQuestions, type Place } from "./shown";
import { decline, toggle, walk } from "./view";
import type { HeadWords } from "./words";

const ROW = [
  "relative flex h-10 min-w-0 shrink-0 items-center gap-2 rounded-t-composer pt-1 text-small",
  "has-[[data-request-head]:hover]:bg-foreground/4",
].join(" ");

const PRESS = [
  "absolute inset-0 cursor-pointer rounded-t-[inherit] outline-none",
  "focus-visible:outline-solid focus-visible:outline-2",
  "focus-visible:-outline-offset-2 focus-visible:outline-ring",
].join(" ");

const QUESTION = "min-w-0 truncate text-muted-foreground";

type SmallProps = {
  name: string;
  isEnabled?: boolean;
  onPress: () => void;
  children: ReactNode;
};

function Small({ name, isEnabled = true, onPress, children }: SmallProps) {
  return (
    <Button
      aria-disabled={!isEnabled || undefined}
      aria-label={name}
      className="size-6 px-0 sm:size-6"
      onClick={isEnabled ? onPress : undefined}
      onMouseDown={keepFocus}
      tabIndex={isEnabled ? 0 : -1}
      title={name}
      variant="ghost"
    >
      {children}
    </Button>
  );
}

function Pager({ index, count }: { index: number; count: number }) {
  return (
    <span className="relative flex shrink-0 items-center text-muted-foreground tabular-nums">
      <Small isEnabled={index > 0} name="Previous request" onPress={() => walk(-1)}>
        <ChevronLeftIcon className="size-3.5" />
      </Small>
      Request {index + 1} of {count}
      <Small isEnabled={index + 1 < count} name="Next request" onPress={() => walk(1)}>
        <ChevronRightIcon className="size-3.5" />
      </Small>
    </span>
  );
}

type HeadProps = { request: Request; place: Place; count: number; words: HeadWords };

export function Head({ request, place: { index, isFolded }, count, words }: HeadProps) {
  const isQuestion = asksQuestions(request);

  return (
    <div className={cn(ROW, isQuestion ? "ps-6 pe-4.5" : "px-3")}>
      <button
        aria-expanded={!isFolded}
        aria-label={words.label}
        className={PRESS}
        data-request-head
        onClick={toggle}
        onMouseDown={keepFocus}
        tabIndex={0}
        type="button"
      />
      {!isQuestion && <ShieldIcon aria-hidden className="size-4 shrink-0 text-[var(--warning)]" />}
      <span className={isQuestion ? QUESTION : "shrink-0 font-medium text-sm"}>{words.name}</span>
      <span className="min-w-0 flex-1 truncate">{isFolded && words.said}</span>
      {words.of && <span className="shrink-0 text-muted-foreground tabular-nums">{words.of}</span>}
      {count > 1 && <Pager count={count} index={index} />}
      <span className="flex shrink-0 items-center">
        <span aria-hidden className="flex size-6 items-center justify-center">
          <ChevronDownIcon className={cn("size-3.5", isFolded && "rotate-180")} />
        </span>
        {isQuestion && (
          <Small name="Decline" onPress={() => decline(request.id)}>
            <XIcon className="size-3.5" />
          </Small>
        )}
      </span>
    </div>
  );
}
