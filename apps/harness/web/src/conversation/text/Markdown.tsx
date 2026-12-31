import type { ComponentProps } from "react";
import ReactMarkdown, {
  type Components,
  defaultUrlTransform,
  type ExtraProps,
} from "react-markdown";
import remarkGfm from "remark-gfm";

import { CodeText } from "../../code/CodeText";
import { languageOfFence } from "@nobs/ui-kit-web/languages";
import { intend, intendHere } from "../../link/store";
import { pageLinked } from "../pages/names";
import { OpenPage } from "../pages/OpenPage";
import { blocksOf } from "./blocks";
import { CopyReply } from "./CopyReply";
import { ThreadLink } from "./ThreadLink";
import { threadLinked } from "./threadNames";
import { textOf, withPages } from "./withPages";

type LinkProps = ComponentProps<"a"> & ExtraProps;
type ImageProps = ComponentProps<"img"> & ExtraProps;
type CodeProps = ComponentProps<"pre"> & ExtraProps;
type SpanProps = ComponentProps<"span"> & ExtraProps & { "data-page"?: string };
type Node = NonNullable<ExtraProps["node"]>["children"][number];

const COPY_CODE = [
  "absolute end-1.5 top-1.5 bg-card opacity-0 group-hover/code:opacity-100",
  "focus-visible:opacity-100",
].join(" ");

function follow(address: string): void {
  const path = pageLinked(address);

  if (path === null) {
    intend({ kind: "openLink", url: address });
  } else {
    intendHere((thread) => ({ kind: "openFile", thread, path }));
  }
}

function Link({ href, children }: LinkProps) {
  const thread = threadLinked(href ?? "");

  if (thread !== null) {
    return <ThreadLink thread={thread}>{children}</ThreadLink>;
  }

  return (
    <a
      href={href}
      onClick={(event) => {
        event.preventDefault();

        if (href) {
          follow(href);
        }
      }}
      rel="noreferrer"
    >
      {children}
    </a>
  );
}

function Span({ "data-page": path, children }: SpanProps) {
  return path === undefined ? <span>{children}</span> : <OpenPage className="ms-1" path={path} />;
}

function ImageAsText({ alt, src }: ImageProps) {
  const address = typeof src === "string" ? src : "";

  return (
    <span data-alt={alt ?? ""}>
      ![{alt}]({address})
    </span>
  );
}

function fenceOf(node: Node | undefined): string {
  const names = node?.type === "element" ? node.properties.className : undefined;
  const name = Array.isArray(names) ? String(names[0]) : "";

  return name.replace(/^language-/, "");
}

function CodeBlock({ node }: CodeProps) {
  const [code] = node?.children ?? [];
  const text = code ? textOf(code).replace(/\n$/, "") : "";
  const language = languageOfFence(fenceOf(code));

  return (
    <div className="group/code relative">
      <pre>
        <code>
          <CodeText text={text} {...(language ? { language } : {})} />
        </code>
      </pre>
      <CopyReply className={COPY_CODE} text={text} what="Copy the code" />
    </div>
  );
}

function addressOf(address: string, name: string): string {
  const isOwn = pageLinked(address) !== null || threadLinked(address) !== null;

  return name === "href" && isOwn ? address : defaultUrlTransform(address);
}

const COMPONENTS: Components = {
  a: Link,
  img: ImageAsText,
  pre: CodeBlock,
  span: Span,
};

const PLUGINS = [remarkGfm];
const OF_PAGES = [withPages];

function Block({ text }: { text: string }) {
  return (
    <ReactMarkdown
      components={COMPONENTS}
      rehypePlugins={OF_PAGES}
      remarkPlugins={PLUGINS}
      urlTransform={addressOf}
    >
      {text}
    </ReactMarkdown>
  );
}

export function Markdown({ text }: { text: string }) {
  return blocksOf(text).map((block, at) => <Block key={at} text={block} />);
}
