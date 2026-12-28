import type { ExtraProps } from "react-markdown";

import { isLocalSite, pageLinked, pageNamed } from "../pages/names";

type Parent = NonNullable<ExtraProps["node"]>;
type Node = Parent["children"][number];
type Tree = { children: Node[] };

const WORD = /(\S+)/;
const AROUND = /^([([{"'“‘]*)(.*?)([)\]}"'”’.,;:!?]*)$/;
const COMMAND = /^(?!\.{0,2}\/|file:).*\s/;
const SITE_BY_NUMBER = "http://[::1]";

export function textOf(node: Node): string {
  if (node.type === "text") {
    return node.value;
  }

  return "children" in node ? node.children.map(textOf).join("") : "";
}

function text(value: string): Node {
  return { type: "text", value };
}

function linkTo(href: string, ...children: Node[]): Node {
  return { type: "element", tagName: "a", properties: { href }, children };
}

function buttonFor(path: string): Node {
  return { type: "element", tagName: "span", properties: { dataPage: path }, children: [] };
}

function ofWord(word: string): Node[] | null {
  const [, front = "", name = "", end = ""] = AROUND.exec(word) ?? [];
  const path = name.includes("/") ? pageNamed(name) : null;

  if (path !== null) {
    return [text(front + name), buttonFor(path), ...(end === "" ? [] : [text(end)])];
  }

  if (name.startsWith(SITE_BY_NUMBER) && isLocalSite(name)) {
    return [text(front), linkTo(name, text(name)), text(end)];
  }

  return null;
}

function ofText(node: Node): Node[] {
  const value = textOf(node);
  const words = value.split(WORD).map((word) => ofWord(word) ?? [text(word)]);

  return words.some(([, more]) => more) ? words.flat() : [node];
}

function ofCode(node: Node): Node[] {
  const value = textOf(node);
  const path = COMMAND.test(value) ? null : pageNamed(value);

  if (path !== null) {
    return [node, buttonFor(path)];
  }

  return isLocalSite(value) ? [linkTo(value, node)] : [node];
}

function ofNode(node: Node): Node[] {
  if (node.type === "text") {
    return ofText(node);
  }

  if (node.type !== "element" || node.tagName === "pre") {
    return [node];
  }

  if (node.tagName === "code") {
    return ofCode(node);
  }

  if (node.tagName === "a") {
    const path = pageLinked(String(node.properties.href ?? ""));

    return path === null ? [node] : [node, buttonFor(path)];
  }

  walk(node);

  return [node];
}

function walk(tree: Tree): void {
  tree.children = tree.children.flatMap(ofNode);
}

export function withPages(): (tree: Tree) => void {
  return walk;
}
