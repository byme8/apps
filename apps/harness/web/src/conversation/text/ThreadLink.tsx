import { MessageSquareIcon } from "lucide-react";
import type { ReactNode } from "react";

import { intend, useTitle } from "../../link/store";
import { piecesOf } from "./threadNames";

const LINK = "cursor-pointer text-[var(--accent-brand)] hover:underline";
const ICON = "me-1 inline size-[0.9em] align-[-0.1em]";

type ThreadLinkProps = { thread: number; children: ReactNode };

export function ThreadLink({ thread, children }: ThreadLinkProps) {
  const title = useTitle(thread);

  if (title === undefined) {
    return <span data-tip="This thread is not in Harness any more">{children}</span>;
  }

  return (
    <a
      aria-label={`Open the thread “${title}”`}
      className={LINK}
      data-tip={`Open thread ${String(thread)}`}
      href={`thread:${String(thread)}`}
      onClick={(event) => {
        event.preventDefault();
        event.stopPropagation();
        intend({ kind: "open", thread });
      }}
    >
      <MessageSquareIcon aria-hidden className={ICON} />
      {title}
    </a>
  );
}

export function WithThreads({ text }: { text: string }) {
  return piecesOf(text).map(({ text: words, thread }, at) =>
    thread === null ? (
      words
    ) : (
      <ThreadLink key={at} thread={thread}>
        {words}
      </ThreadLink>
    ),
  );
}
