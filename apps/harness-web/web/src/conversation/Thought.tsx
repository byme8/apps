const LOOK = "readable px-1 whitespace-pre-wrap wrap-anywhere text-reading text-muted-foreground";

export function Thought({ text }: { text: string }) {
  return <p className={LOOK}>{text.trimEnd()}</p>;
}
