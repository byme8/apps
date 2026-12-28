import {
  ArrowLeftRightIcon,
  BrainIcon,
  CircleQuestionMarkIcon,
  EyeIcon,
  GlobeIcon,
  type LucideIcon,
  MessageCircleIcon,
  SearchIcon,
  SquarePenIcon,
  TerminalIcon,
  Trash2Icon,
  WrenchIcon,
} from "lucide-react";

import type { ToolKind } from "../../link/types";

const GLYPHS: Record<ToolKind, LucideIcon> = {
  read: EyeIcon,
  edit: SquarePenIcon,
  delete: Trash2Icon,
  move: ArrowLeftRightIcon,
  search: SearchIcon,
  execute: TerminalIcon,
  think: BrainIcon,
  fetch: GlobeIcon,
  switchMode: ArrowLeftRightIcon,
  question: CircleQuestionMarkIcon,
  lookUp: SearchIcon,
  thread: MessageCircleIcon,
  other: WrenchIcon,
};

export function Glyph({ tool, isFailed = false }: { tool: ToolKind; isFailed?: boolean }) {
  const Icon = GLYPHS[tool];
  const color = isFailed ? "text-destructive-foreground/70" : "text-muted-foreground/88";

  return <Icon aria-hidden className={`size-4 shrink-0 ${color}`} />;
}
