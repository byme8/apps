import { memo } from "react";
import ReactMarkdown, { type Components } from "react-markdown";
import remarkGfm from "remark-gfm";

import { cn } from "../cn";

export type MarkdownComponents = Components;

const PLUGINS = [remarkGfm];

type MarkdownProps = { className?: string; components: MarkdownComponents; text: string };

export const Markdown = memo(function Markdown({ className, components, text }: MarkdownProps) {
  return (
    <div className={cn("markdown", className)} data-slot="markdown" dir="auto">
      <ReactMarkdown components={components} remarkPlugins={PLUGINS}>
        {text}
      </ReactMarkdown>
    </div>
  );
});
